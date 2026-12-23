//! `flow_tool` (`dagayn.tools.flow_dispatcher.flow_func`): the entry points
//! that reach a symbol, every entry point per unit, or the call paths
//! between symbols.

use serde_json::{Map, Value};

use crate::{Args, Context, Payload, flow_path, open_graph, resolve_repo, seal_dispatch};

const DECLARED: &[&str] = &[
    "mode",
    "limit",
    "detail_level",
    "target",
    "symbols",
    "repo_root",
];

pub(crate) fn flow(context: &Context, arguments: &Map<String, Value>) -> Option<Payload> {
    let args = Args::new(arguments, DECLARED)?;
    let text = |key: &str, default: &'static str, allowed: &[&str]| -> Option<String> {
        match arguments.get(key) {
            None => Some(default.to_string()),
            Some(Value::String(value)) if allowed.contains(&value.as_str()) => Some(value.clone()),
            Some(_) => None,
        }
    };
    let mode = text("mode", "entry_points", &["entry_points", "path"])?;
    let detail_level = text("detail_level", "standard", &["minimal", "standard"])?;
    let limit = args.integer("limit", 10)?;
    let target = args.optional_string("target")?.filter(|t| !t.is_empty());
    // Python explains a request that mixes the two modes' arguments.
    let symbols: Option<Vec<&str>> = match arguments.get("symbols") {
        None | Some(Value::Null) => None,
        Some(Value::Array(names)) => Some(names.iter().map(Value::as_str).collect::<Option<_>>()?),
        Some(_) => return None,
    };
    let accepted = match &symbols {
        Some(names) => {
            mode == "path"
                && target.is_none()
                && (flow_path::MIN_SYMBOLS..=flow_path::MAX_SYMBOLS).contains(&names.len())
                && names.iter().all(|name| !name.is_empty())
        }
        None => mode == "entry_points",
    };
    if !accepted {
        return None;
    }
    let root = resolve_repo(context, args.optional_string("repo_root")?)?;
    let runtime = context.runtime.clone()?;
    let graph = open_graph(&root)?;
    let answerability = graph.answerability()?;
    let out = match (symbols, target) {
        (Some(symbols), _) => flow_path::paths(
            &graph.store,
            arguments,
            &answerability,
            &symbols,
            limit,
            &detail_level,
        )?,
        (None, Some(target)) => crate::entry_points::entry_points(
            &graph.store,
            arguments,
            &answerability,
            target,
            limit,
            &detail_level,
        )?,
        (None, None) => crate::entry_points::entry_point_map(
            &graph.store,
            &root,
            &answerability,
            limit,
            &detail_level,
        )?,
    };
    Some(seal_dispatch(
        out,
        crate::Dispatch {
            mode: &mode,
            subtool: &mode,
            runtime,
            trailing: Vec::new(),
            repo: graph.repo_context(),
        },
    ))
}
