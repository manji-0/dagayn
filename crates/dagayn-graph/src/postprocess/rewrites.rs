//! Which edges a run of passes has rewritten, so that a pass that runs again
//! looks only at the calls whose answer may have changed.
//!
//! The call-resolution passes repeat until nothing changes, and after an
//! update nearly every call of the graph is settled: without this, each
//! repeat reads tens of thousands of calls to find that out again.

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use crate::*;

/// The ids of the `edges` rows updated on a connection, in order.
pub(crate) struct RewriteLog(Arc<Mutex<Vec<i64>>>);

impl RewriteLog {
    /// Record updates on `conn` until [`Self::stop`]. Inserts and deletes are
    /// not recorded: no pass that repeats makes any.
    pub(crate) fn start(conn: &mut Connection) -> Result<Self> {
        let ids = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&ids);
        conn.update_hook(Some(
            move |action: rusqlite::hooks::Action, _: &str, table: &str, id: i64| {
                if action == rusqlite::hooks::Action::SQLITE_UPDATE && table == "edges" {
                    sink.lock().unwrap_or_else(|err| err.into_inner()).push(id);
                }
            },
        ))?;
        Ok(Self(ids))
    }

    pub(crate) fn stop(conn: &mut Connection) -> Result<()> {
        conn.update_hook(None::<fn(rusqlite::hooks::Action, &str, &str, i64)>)?;
        Ok(())
    }

    fn ids(&self) -> std::sync::MutexGuard<'_, Vec<i64>> {
        self.0.lock().unwrap_or_else(|err| err.into_inner())
    }
}

/// The edges one run of a pass has to look at.
#[derive(Debug, PartialEq)]
pub(crate) enum Scope {
    Every,
    /// Only these, sorted.
    Only(Vec<i64>),
}

impl Scope {
    pub(crate) fn is_empty(&self) -> bool {
        matches!(self, Self::Only(ids) if ids.is_empty())
    }

    /// The scope as a JSON array of ids; `None` for every edge.
    pub(crate) fn json(&self) -> Result<Option<String>> {
        match self {
            Self::Every => Ok(None),
            Self::Only(ids) => Ok(Some(serde_json::to_string(ids)?)),
        }
    }

    /// This scope and the calls made from the same functions: a call on the
    /// result of another call reads that call, which its own function makes.
    pub(crate) fn with_sibling_calls(self, tx: &Transaction<'_>) -> Result<Self> {
        let Self::Only(ids) = &self else {
            return Ok(self);
        };
        if ids.is_empty() {
            return Ok(self);
        }
        let mut stmt = tx.prepare_cached(
            "SELECT id FROM edges WHERE kind = 'CALLS' AND source_qualified IN \
                 (SELECT source_qualified FROM edges \
                  WHERE id IN (SELECT value FROM json_each(?))) \
             ORDER BY id",
        )?;
        let rows = stmt.query_map([serde_json::to_string(ids)?], |row| row.get(0))?;
        Ok(Self::Only(rows.collect::<std::result::Result<_, _>>()?))
    }
}

/// Where the last run of one pass began in the log. A pass whose answer for a
/// call depends only on that call's row, and on tables nothing rewrites
/// meanwhile, needs to see again only the rows rewritten since then (its own
/// rewrites included).
#[derive(Default)]
pub(crate) struct LastRun(Option<usize>);

impl LastRun {
    /// The scope of the run that begins now.
    pub(crate) fn next(&mut self, log: &RewriteLog) -> Scope {
        let ids = log.ids();
        let scope = match self.0 {
            None => Scope::Every,
            Some(began) => {
                let mut rewritten = ids[began..].to_vec();
                rewritten.sort_unstable();
                rewritten.dedup();
                Scope::Only(rewritten)
            }
        };
        self.0 = Some(ids.len());
        scope
    }
}

/// Edge ids, sorted, and the same as a JSON array for
/// `id IN (SELECT value FROM json_each(?))`.
pub(crate) struct EdgeIds {
    ids: Vec<i64>,
    json: String,
}

impl EdgeIds {
    pub(crate) fn new(ids: Vec<i64>) -> Result<Self> {
        let json = serde_json::to_string(&ids)?;
        Ok(Self { ids, json })
    }

    pub(crate) fn json(&self) -> &str {
        &self.json
    }

    /// Those of these ids that are in `scope`, as JSON.
    pub(crate) fn within(&self, scope: &Scope) -> Result<Cow<'_, str>> {
        match scope {
            Scope::Every => Ok(Cow::Borrowed(&self.json)),
            Scope::Only(ids) => {
                let both: Vec<i64> = ids
                    .iter()
                    .copied()
                    .filter(|id| self.ids.binary_search(id).is_ok())
                    .collect();
                Ok(Cow::Owned(serde_json::to_string(&both)?))
            }
        }
    }
}
