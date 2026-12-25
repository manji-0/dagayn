//! `architecture_analysis_tool(mode="stability")`: the Stable Dependencies
//! and Stable Abstractions measures of every scope, and every dependency they
//! come from. Numbers that were asked for, not findings: which of them is a
//! defect depends on what the design intends
//! (docs/plans/STABILITY-FINDING-TARGET.md).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value, json};

use crate::Ordered;
use crate::architecture::{Snapshot, View, sap_metrics};
use crate::cycles::{CycleRequest, Hops, import_hops};
use crate::suggestions::round_to;

/// Every scope and dependency, before any output budget.
pub(crate) struct Measured {
    pub scopes: Vec<Value>,
    /// Against the Stable Dependencies Principle first, widest gap first.
    pub dependencies: Vec<Value>,
    pub violations: usize,
}

pub(crate) fn measure(
    request: &CycleRequest<'_>,
    snapshot: &Snapshot,
    view: &View,
    hops: &Hops<'_>,
) -> Measured {
    let mut dependents: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut dependencies: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (from, to) in hops.keys() {
        dependencies.entry(from).or_default().insert(to);
        dependencies.entry(to).or_default();
        dependents.entry(to).or_default().insert(from);
        dependents.entry(from).or_default();
    }
    // Ca and Ce are never both 0: a scope is here for a dependency.
    let instability: BTreeMap<&str, f64> = dependencies
        .iter()
        .map(|(scope, to)| {
            let (ca, ce) = (dependents[scope].len(), to.len());
            (*scope, ce as f64 / (ca + ce) as f64)
        })
        .collect();
    let abstractness: HashMap<String, (i64, i64)> =
        sap_metrics(snapshot, view, request.scope_kind, None)
            .iter()
            .filter_map(|metric| {
                let types = (metric["na"].as_i64()?, metric["nt"].as_i64()?);
                Some((metric["scope_key"].as_str()?.to_string(), types))
            })
            .collect();
    let scopes: Vec<Value> = instability
        .iter()
        .map(|(scope, i)| {
            let mut row = json!({
                "scope": scope,
                "ca": dependents[scope].len(),
                "ce": dependencies[scope].len(),
                "instability": round_to(*i, 4),
            });
            // Without a type there is nothing abstract or concrete to weigh.
            if let Some((abstract_types, types)) =
                abstractness.get(*scope).filter(|(_, types)| *types > 0)
            {
                let a = *abstract_types as f64 / *types as f64;
                row["abstractness"] = json!(round_to(a, 4));
                row["distance"] = json!(round_to((a + i - 1.0).abs(), 4));
                row["abstract_types"] = json!(abstract_types);
                row["types"] = json!(types);
            }
            row
        })
        .collect();
    let rise = |from: &str, to: &str| instability[to] - instability[from];
    let mut pairs: Vec<_> = hops.iter().collect();
    // Against the principle first, widest gap first; then by name.
    pairs.sort_by(|((a, b), _), ((c, d), _)| {
        let (left, right) = (rise(a, b).max(0.0), rise(c, d).max(0.0));
        right.total_cmp(&left).then_with(|| (a, b).cmp(&(c, d)))
    });
    let violations = pairs.iter().filter(|((a, b), _)| rise(a, b) > 0.0).count();
    let dependencies: Vec<Value> = pairs
        .into_iter()
        .map(|((from, to), examples)| {
            let first = &examples[0];
            json!({
                "from": from,
                "to": to,
                "imports": examples.len(),
                "violates_sdp": rise(from, to) > 0.0,
                "rise": round_to(rise(from, to), 4),
                "file": first.from,
                "line": first.line,
                "imported": first.to,
            })
        })
        .collect();
    Measured {
        scopes,
        dependencies,
        violations,
    }
}

pub(crate) fn stability(request: &CycleRequest<'_>, snapshot: &Snapshot) -> Ordered {
    let view = request.view(snapshot);
    let hops = import_hops(request, snapshot, &view);
    let Measured {
        scopes,
        dependencies: edges,
        violations: against,
    } = measure(request, snapshot, &view, &hops);
    let (scope_count, pair_count) = (scopes.len(), edges.len());
    let mut out = Ordered::default()
        .put("status", "ok")
        .put("summary", "")
        .put("scopes", json!(scopes))
        .put("dependencies", json!(edges))
        .put("violation_count", against)
        .put("scope_kind", request.scope_kind)
        .put("artifact_scope", request.artifact_scope);
    if let Some(kind) = request.import_kind {
        out = out.put("import_kind", kind);
    }
    if let Some(prefixes) = request.unit_filter {
        out = out.put("unit_filter", json!(prefixes));
    }
    out = out.apply_output_budget(
        if request.detail_level == "minimal" {
            crate::MINIMAL_BUDGET
        } else {
            crate::STANDARD_BUDGET
        },
        &["dependencies", "scopes"],
    );
    let shown = |key: &str| out.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    let complete = shown("scopes") == scope_count && shown("dependencies") == pair_count;
    let counted = match request.import_kind {
        Some(kind) => format!("only {kind} imports"),
        None => "every import, also inside a function or for type checking only".to_string(),
    };
    let filter = match request.unit_filter {
        Some(_) => " Only scopes under unit_filter count, on both sides.",
        None => "",
    };
    let rest = if complete {
        "This is every dependency the graph's resolved imports form.".to_string()
    } else {
        format!(
            "Showing {} of the dependencies and {} of the scopes; narrow with unit_filter.",
            shown("dependencies"),
            shown("scopes")
        )
    };
    let summary = format!(
        "{scope_count} {kind}(s), {pair_count} dependencies between them, {against} against the \
         Stable Dependencies Principle (on a scope with a higher I, however small the gap). \
         I = Ce / (Ca + Ce); Ce counts the scopes one imports, Ca those that import it. \
         A = abstract / all top-level types; D = |A + I - 1|. Counted: {counted}; tests' imports \
         are not.{filter} {rest}",
        kind = request.scope_kind,
    );
    out.set("summary", json!(summary))
        .put("results_complete", complete)
}
