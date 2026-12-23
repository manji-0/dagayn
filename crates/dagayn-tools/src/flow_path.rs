//! `flow_tool(mode="path")`: how the named symbols call one another
//! (docs/plans/FLOW-TOOL-TARGET.md#paths-between-symbols).
//!
//! From each symbol, a breadth-first search over the edges the entry-point
//! search follows backwards (`CALLS` plus reportable `CROSS_ARTIFACT` hops)
//! gives one shortest call chain to each other symbol, stopping at the first
//! one on each path. Where the calls leave the symbols in separate groups,
//! `possible_links` names the places a static path may continue at run time,
//! from facts the graph already records. Nothing is added to the graph, and
//! a possible link is never part of a chain.

use std::collections::{HashMap, HashSet};

use dagayn_graph::{GraphEdge, GraphNode, GraphStore};
use serde_json::{Map, Value, json};

use crate::Ordered;
use crate::answerability::Answerability;
use crate::entry_points::{MAX_VISITED, resolve};
use crate::query::node_dict;

/// Symbols one call connects: each is searched from, and each pair in
/// separate groups is searched for possible links.
pub(crate) const MIN_SYMBOLS: usize = 2;
pub(crate) const MAX_SYMBOLS: usize = 8;

type Adjacency = HashMap<String, Vec<String>>;

/// What a breadth-first search met: each node's step back towards the start
/// and its distance.
struct Reach {
    back: HashMap<String, (Option<String>, usize)>,
    truncated: bool,
}

impl Reach {
    /// Search `edges` from `start`. A node in `stops` other than the start
    /// is met and not walked past.
    fn from(edges: &Adjacency, start: &str, stops: &HashSet<&str>) -> Self {
        let mut back = HashMap::from([(start.to_string(), (None, 0))]);
        let mut frontier = vec![start.to_string()];
        let mut truncated = false;
        let mut depth = 0;
        while !frontier.is_empty() && !truncated {
            depth += 1;
            let mut next = Vec::new();
            'level: for node in &frontier {
                if node != start && stops.contains(node.as_str()) {
                    continue;
                }
                for other in edges.get(node).into_iter().flatten() {
                    if back.contains_key(other) {
                        continue;
                    }
                    if back.len() > MAX_VISITED {
                        truncated = true;
                        break 'level;
                    }
                    back.insert(other.clone(), (Some(node.clone()), depth));
                    next.push(other.clone());
                }
            }
            frontier = next;
        }
        Self { back, truncated }
    }

    fn depth(&self, node: &str) -> Option<usize> {
        self.back.get(node).map(|(_, depth)| *depth)
    }

    /// `node`, then each step back to the start.
    fn trail(&self, node: &str) -> Vec<String> {
        let mut trail = vec![node.to_string()];
        while let Some((Some(step), _)) = self.back.get(&trail[trail.len() - 1]) {
            trail.push(step.clone());
        }
        trail
    }

    /// The nodes met, in name order.
    fn nodes(&self) -> Vec<String> {
        let mut nodes: Vec<String> = self.back.keys().cloned().collect();
        nodes.sort_unstable();
        nodes
    }
}

/// The calls between nodes of the graph, both ways.
struct Calls {
    out: Adjacency,
    into: Adjacency,
}

impl Calls {
    fn load(store: &GraphStore) -> Option<Self> {
        let known: HashSet<String> = store
            .get_all_nodes_filtered(false)
            .ok()?
            .into_iter()
            .map(|node| node.qualified_name)
            .collect();
        let (mut out, _) = store.get_flow_edge_data().ok()?;
        let mut into: Adjacency = HashMap::new();
        out.retain(|caller, _| known.contains(caller));
        for (caller, callees) in &mut out {
            callees.retain(|callee| known.contains(callee));
            callees.sort_unstable();
            callees.dedup();
            for callee in callees {
                into.entry(callee.clone()).or_default().push(caller.clone());
            }
        }
        for callers in into.values_mut() {
            callers.sort_unstable();
        }
        Some(Self { out, into })
    }
}

/// The declared supertypes of each type: a node's qualified name, or the
/// bare name of one the graph has no node for.
struct Supertypes(Adjacency);

impl Supertypes {
    fn load(store: &GraphStore) -> Option<Self> {
        let mut bases: Adjacency = HashMap::new();
        for kind in ["INHERITS", "IMPLEMENTS"] {
            for edge in store.get_edges_by_kind(kind, false).ok()? {
                bases
                    .entry(edge.source_qualified)
                    .or_default()
                    .push(edge.target_qualified);
            }
        }
        Some(Self(bases))
    }

    /// `of` and everything it inherits from or implements.
    fn all(&self, of: &str) -> HashSet<String> {
        let mut met = HashSet::from([of.to_string()]);
        let mut frontier = vec![of.to_string()];
        while let Some(current) = frontier.pop() {
            for base in self.0.get(&current).into_iter().flatten() {
                if met.insert(base.clone()) {
                    frontier.push(base.clone());
                }
            }
        }
        met
    }
}

/// The type a method belongs to: `a.py::Store` for `a.py::Store.save`.
fn owner(node: &GraphNode) -> Option<&str> {
    node.parent_name.as_ref()?;
    node.qualified_name
        .strip_suffix(node.name.as_str())?
        .strip_suffix('.')
}

/// The last name of a qualified or dotted one.
fn bare(name: &str) -> &str {
    name.rsplit([':', '.']).next().unwrap_or(name)
}

/// A place where the calls from one symbol may reach another at run time.
struct Link {
    kind: &'static str,
    /// The symbols it would connect, as positions in the request.
    ends: (usize, usize),
    /// Where the code hands over: a caller, or what uses the value.
    site: String,
    file: String,
    line: i64,
    candidate: String,
    receiver_type: Option<String>,
    /// Functions of the candidate's name in the graph.
    same_name: usize,
    /// From the first symbol to the site, when the calls reach it.
    to_site: Option<Vec<String>>,
    from_candidate: Vec<String>,
}

impl Link {
    fn distance(&self) -> usize {
        self.to_site.as_ref().map_or(0, Vec::len) + self.from_candidate.len()
    }

    fn claim(&self) -> &'static str {
        match self.kind {
            "override" => "the call names a base method that the candidate overrides",
            "value_use" => {
                "the candidate is passed or stored as a value here; whoever holds it may call it"
            }
            _ => "the graph could not bind this call; the candidate has the name it calls",
        }
    }

    fn value(&self, symbols: &[GraphNode], detail_level: &str) -> Value {
        let mut out = json!({
            "kind": self.kind,
            "from": symbols[self.ends.0].qualified_name,
            "to": symbols[self.ends.1].qualified_name,
            "site": self.site,
            "file": self.file,
            "line": self.line,
            "candidate": self.candidate,
            "same_name_count": self.same_name,
        });
        if let Some(receiver) = &self.receiver_type {
            out["receiver_type"] = json!(receiver);
        }
        if detail_level != "minimal" {
            out["claim"] = json!(self.claim());
            out["chain_to_site"] = json!(self.to_site);
            out["chain_from_candidate"] = json!(self.from_candidate);
        }
        out
    }
}

/// Facts the search for links reads once for every pair.
struct LinkFacts {
    supertypes: Supertypes,
    functions_by_name: HashMap<String, usize>,
    nodes: HashMap<String, GraphNode>,
}

impl LinkFacts {
    fn load(store: &GraphStore) -> Option<Self> {
        let mut functions_by_name: HashMap<String, usize> = HashMap::new();
        let mut nodes = HashMap::new();
        for node in store.get_all_nodes_filtered(false).ok()? {
            if node.kind == "Function" {
                *functions_by_name.entry(node.name.clone()).or_default() += 1;
            }
            nodes.insert(node.qualified_name.clone(), node);
        }
        Some(Self {
            supertypes: Supertypes::load(store)?,
            functions_by_name,
            nodes,
        })
    }

    /// Whether a call on a receiver of type `receiver` can be `method`'s. A
    /// Go type names no interface it satisfies, so there the type does not
    /// decide; the link carries it for the reader.
    fn receiver_allows(&self, receiver: Option<&str>, method: &GraphNode) -> bool {
        let (Some(receiver), Some(owner)) = (receiver, owner(method)) else {
            return true;
        };
        method.language == "go"
            || self
                .supertypes
                .all(owner)
                .iter()
                .any(|name| bare(name) == bare(receiver))
    }
}

/// The links from what `ends.0` reaches (`ahead`) to what reaches `ends.1`
/// (`behind`), which have no node in common.
fn links_between(
    store: &GraphStore,
    facts: &LinkFacts,
    ends: (usize, usize),
    ahead: &Reach,
    behind: &Reach,
) -> Option<Vec<Link>> {
    let mut candidates: HashMap<&str, Vec<&GraphNode>> = HashMap::new();
    let behind_names = behind.nodes();
    for name in &behind_names {
        if let Some(node) = facts.nodes.get(name)
            && node.kind == "Function"
            && !node.is_test
        {
            candidates.entry(node.name.as_str()).or_default().push(node);
        }
    }
    let ahead_names = ahead.nodes();
    let to_site = |site: &str| {
        ahead.depth(site).map(|_| {
            let mut trail = ahead.trail(site);
            trail.reverse();
            trail
        })
    };
    let link = |kind, edge: &GraphEdge, candidate: &GraphNode, receiver: Option<&str>| Link {
        kind,
        ends,
        site: edge.source_qualified.clone(),
        file: edge.file_path.clone(),
        line: edge.line,
        candidate: candidate.qualified_name.clone(),
        receiver_type: receiver.map(str::to_string),
        same_name: facts
            .functions_by_name
            .get(&candidate.name)
            .copied()
            .unwrap_or(0),
        to_site: to_site(&edge.source_qualified),
        from_candidate: behind.trail(&candidate.qualified_name),
    };

    let mut links = Vec::new();
    let calls = store
        .get_edges_by_sources(&ahead_names, &["CALLS".to_string()])
        .ok()?;
    for caller in &ahead_names {
        for edge in calls.get(caller).into_iter().flatten() {
            let flag = |key: &str| edge.extra.get(key) == Some(&Value::Bool(true));
            if flag("external") || flag("callee_local") {
                continue;
            }
            let named = candidates.get(bare(&edge.target_qualified));
            match facts.nodes.get(&edge.target_qualified) {
                // Bound to a method the candidate overrides.
                Some(base) => {
                    let Some(base_type) = owner(base) else {
                        continue;
                    };
                    for candidate in named.into_iter().flatten() {
                        if let Some(owner) = owner(candidate)
                            && owner != base_type
                            && facts.supertypes.all(owner).contains(base_type)
                        {
                            links.push(link("override", edge, candidate, Some(bare(base_type))));
                        }
                    }
                }
                // Left as written: nothing in the graph accounts for it.
                None => {
                    let receiver = edge.extra.get("receiver_type").and_then(Value::as_str);
                    for candidate in named.into_iter().flatten() {
                        if facts.receiver_allows(receiver, candidate) {
                            links.push(link("unresolved_call", edge, candidate, receiver));
                        }
                    }
                }
            }
        }
    }

    // A value used where the calls do not go still counts when it is used at
    // the top level of a file they do go through: a dispatch table.
    let files: HashSet<&str> = ahead_names
        .iter()
        .filter_map(|name| facts.nodes.get(name))
        .map(|node| node.file_path.as_str())
        .collect();
    let uses = store
        .get_edges_by_targets(&behind_names, &["REFERENCES".to_string()])
        .ok()?;
    for name in &behind_names {
        let Some(candidate) = facts.nodes.get(name).filter(|node| node.kind == "Function") else {
            continue;
        };
        for edge in uses.get(name).into_iter().flatten() {
            let in_reach = ahead.depth(&edge.source_qualified).is_some();
            let table = files.contains(edge.file_path.as_str())
                && facts
                    .nodes
                    .get(&edge.source_qualified)
                    .is_some_and(|node| node.kind != "Function" && node.kind != "Test");
            // A reference with a role is a type, a decorator, or a mention.
            if edge.extra.get("relationship_role").is_none() && (in_reach || table) {
                links.push(link("value_use", edge, candidate, None));
            }
        }
    }
    Some(links)
}

/// Same-name functions past which a name alone says little (`get`, `new`):
/// such a link sorts after the others.
const COMMON_NAME: usize = 3;

/// Nearest first, a common name last; each site and candidate once.
fn ranked(mut links: Vec<Link>) -> Vec<Link> {
    links.sort_by(|a, b| {
        let key = |link: &Link| {
            (
                link.kind == "unresolved_call" && link.same_name > COMMON_NAME,
                link.distance(),
                link.ends,
                link.line,
            )
        };
        key(a)
            .cmp(&key(b))
            .then_with(|| (&a.site, &a.candidate).cmp(&(&b.site, &b.candidate)))
    });
    let mut seen = HashSet::new();
    links.retain(|link| seen.insert((link.site.clone(), link.line, link.candidate.clone())));
    links
}

struct Path {
    ends: (usize, usize),
    chain: Vec<String>,
}

/// Each hop's call: the first line it is made on, and how sure the graph is.
fn hops(store: &GraphStore, chain: &[String]) -> Option<Vec<Value>> {
    let kinds = ["CALLS".to_string(), "CROSS_ARTIFACT".to_string()];
    let edges = store.get_edges_by_sources(chain, &kinds).ok()?;
    chain
        .windows(2)
        .map(|pair| {
            let edge = edges
                .get(&pair[0])?
                .iter()
                .filter(|edge| edge.target_qualified == pair[1])
                .min_by_key(|edge| edge.line)?;
            Some(json!({
                "file": edge.file_path,
                "line": edge.line,
                "confidence_tier": edge.confidence_tier.as_str(),
            }))
        })
        .collect()
}

/// The symbols in the groups the paths join, each group in request order.
fn groups(count: usize, paths: &[Path]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..count).collect();
    for path in paths {
        let (from, to) = (group[path.ends.0], group[path.ends.1]);
        for entry in &mut group {
            if *entry == to {
                *entry = from;
            }
        }
    }
    let mut out: Vec<(usize, Vec<usize>)> = Vec::new();
    for (symbol, id) in group.into_iter().enumerate() {
        match out.iter_mut().find(|(known, _)| *known == id) {
            Some((_, members)) => members.push(symbol),
            None => out.push((id, vec![symbol])),
        }
    }
    out.into_iter().map(|(_, members)| members).collect()
}

/// The reply for a symbol that names no node, or several.
fn unresolved(
    arguments: &Map<String, Value>,
    answerability: &Answerability,
    symbols: &[&str],
    position: usize,
    candidates: &[GraphNode],
) -> Ordered {
    let symbol = symbols[position];
    let (status, summary, reason, effect) = if candidates.is_empty() {
        (
            "not_found",
            format!("No node named '{symbol}'."),
            "target_not_found",
            "no node has this qualified name or name in the current graph",
        )
    } else {
        (
            "ambiguous",
            format!("Multiple matches for '{symbol}'. Please use a qualified name."),
            "ambiguous_target",
            "paths were not searched for a unique node",
        )
    };
    let mut missingness = answerability.missingness();
    missingness.push(json!({
        "reason_code": reason,
        "severity": "medium",
        "claim_effect": effect,
    }));
    let shown: Vec<Value> = candidates.iter().map(node_dict).collect();
    let next: Vec<Value> = shown
        .iter()
        .take(crate::next::MAX_NEXT)
        .map(|candidate| {
            let mut retried: Vec<Value> = symbols.iter().map(|name| json!(name)).collect();
            retried[position] = candidate["qualified_name"].clone();
            let mut args = json!({"mode": "path", "symbols": retried});
            if arguments.get("detail_level") == Some(&json!("minimal")) {
                args["detail_level"] = json!("minimal");
            }
            crate::next::call(
                "flow_tool",
                args,
                format!(
                    "'{symbol}' as the {} in {}",
                    candidate["kind"].as_str().unwrap_or("node"),
                    candidate["file_path"].as_str().unwrap_or("the graph"),
                ),
            )
        })
        .collect();
    let mut out = Ordered::default()
        .put("status", status)
        .put("summary", summary)
        .put("symbol", symbol);
    if !shown.is_empty() {
        out = out.put("candidates", json!(shown));
    }
    out.put("next", Value::Array(next))
        .put("answerability", answerability.full())
        .put("missingness", json!(missingness))
}

/// `flow_tool(mode="path")`. `limit` caps the possible links; every path is
/// listed, at most one per ordered pair of symbols.
pub(crate) fn paths(
    store: &GraphStore,
    arguments: &Map<String, Value>,
    answerability: &Answerability,
    names: &[&str],
    limit: i64,
    detail_level: &str,
) -> Option<Ordered> {
    let mut symbols: Vec<GraphNode> = Vec::new();
    for (position, name) in names.iter().enumerate() {
        let candidates = match resolve(store, name)? {
            Ok(Some(node)) => {
                if !symbols
                    .iter()
                    .any(|known| known.qualified_name == node.qualified_name)
                {
                    symbols.push(node);
                }
                continue;
            }
            Ok(None) => Vec::new(),
            Err(candidates) => candidates,
        };
        return Some(unresolved(
            arguments,
            answerability,
            names,
            position,
            &candidates,
        ));
    }

    let calls = Calls::load(store)?;
    let named: HashSet<&str> = symbols
        .iter()
        .map(|node| node.qualified_name.as_str())
        .collect();
    let mut truncated = false;
    let mut found: Vec<Path> = Vec::new();
    for (from, symbol) in symbols.iter().enumerate() {
        let reach = Reach::from(&calls.out, &symbol.qualified_name, &named);
        truncated |= reach.truncated;
        for (to, other) in symbols.iter().enumerate() {
            if from != to && reach.depth(&other.qualified_name).is_some() {
                let mut chain = reach.trail(&other.qualified_name);
                chain.reverse();
                found.push(Path {
                    ends: (from, to),
                    chain,
                });
            }
        }
    }

    let groups = groups(symbols.len(), &found);
    let mut links = Vec::new();
    if groups.len() > 1 {
        let facts = LinkFacts::load(store)?;
        let everywhere = HashSet::new();
        let reach = |edges: &Adjacency| -> Vec<Reach> {
            symbols
                .iter()
                .map(|node| Reach::from(edges, &node.qualified_name, &everywhere))
                .collect()
        };
        let (ahead, behind) = (reach(&calls.out), reach(&calls.into));
        truncated |= ahead.iter().chain(&behind).any(|reach| reach.truncated);
        for (index, group) in groups.iter().enumerate() {
            for other in groups.iter().skip(index + 1) {
                for (&a, &b) in group.iter().flat_map(|a| other.iter().map(move |b| (a, b))) {
                    for ends in [(a, b), (b, a)] {
                        links.extend(links_between(
                            store,
                            &facts,
                            ends,
                            &ahead[ends.0],
                            &behind[ends.1],
                        )?);
                    }
                }
            }
        }
        links = ranked(links);
    }

    let keep = usize::try_from(limit.max(0)).unwrap_or(usize::MAX);
    let omitted = links.len().saturating_sub(keep);
    links.truncate(keep);
    let name = |position: usize| json!(symbols[position].qualified_name);
    let mut shown_paths = Vec::new();
    for path in &found {
        let mut value = json!({
            "from": name(path.ends.0),
            "to": name(path.ends.1),
            "hops": path.chain.len() - 1,
            "chain": path.chain,
        });
        if detail_level != "minimal" {
            value["calls"] = Value::Array(hops(store, &path.chain)?);
        }
        shown_paths.push(value);
    }
    let shown_links: Vec<Value> = links
        .iter()
        .map(|link| link.value(&symbols, detail_level))
        .collect();

    let connected = groups.len() == 1;
    let summary = if connected {
        format!(
            "Static calls connect all {} symbol(s) through {} path(s).",
            symbols.len(),
            found.len()
        )
    } else {
        format!(
            "Static calls leave the {} symbols in {} separate groups ({} path(s)); {} possible \
             run-time link(s) between them.",
            symbols.len(),
            groups.len(),
            found.len(),
            links.len() + omitted
        )
    };
    let mut missingness = answerability.missingness();
    if !connected {
        missingness.push(json!({
            "reason_code": "static_calls_only",
            "severity": "medium",
            "claim_effect": "no static path is not proof that no run-time path exists; possible_links are leads from names, overrides, and values, not calls the graph has",
        }));
    }
    if truncated {
        missingness.push(json!({
            "reason_code": "truncated_search",
            "severity": "medium",
            "claim_effect": format!("a search stopped after {MAX_VISITED} functions; farther paths and links are not listed"),
        }));
    }
    let next: Vec<Value> = if connected {
        // The steps between the symbols are what the caller did not name.
        found
            .iter()
            .flat_map(|path| &path.chain[1..path.chain.len() - 1])
            .fold(Vec::new(), |mut steps: Vec<&String>, step| {
                if !steps.contains(&step) {
                    steps.push(step);
                }
                steps
            })
            .into_iter()
            .map(|step| (step.clone(), "read a step between the symbols".to_string()))
            .collect::<Vec<_>>()
    } else {
        links
            .iter()
            .map(|link| {
                (
                    link.site.clone(),
                    format!("check whether line {} runs {}", link.line, link.candidate),
                )
            })
            .collect()
    }
    .into_iter()
    .take(crate::next::MAX_NEXT)
    .map(|(target, why)| {
        let pattern = if target.contains("::") {
            "source_of"
        } else {
            "file_summary"
        };
        crate::next::call(
            "query_graph_tool",
            json!({"pattern": pattern, "target": target}),
            why,
        )
    })
    .collect();
    let mut out = Ordered::default()
        .put("status", "ok")
        .put("summary", summary)
        .put("connected", connected)
        .put("next", Value::Array(next))
        .put("paths", Value::Array(shown_paths));
    if !connected {
        let named: Vec<Vec<Value>> = groups
            .iter()
            .map(|group| group.iter().map(|&symbol| name(symbol)).collect())
            .collect();
        out = out
            .put("groups", json!(named))
            .put("possible_links", Value::Array(shown_links))
            .put("possible_links_omitted", omitted);
    }
    Some(
        out.put("truncated", truncated)
            .put("answerability", answerability.full())
            .put("missingness", json!(missingness)),
    )
}
