use rayon::prelude::*;

use crate::helpers::*;
use crate::*;

pub(crate) const FTS_COUNT_KEY: &str = "fts_indexed_node_count";
pub(crate) const FTS_BUILT_AT_KEY: &str = "fts_indexed_at";
pub(crate) const FTS_SEGMENTER_KEY: &str = "fts_segmenter";
pub(crate) const FTS_SEGMENTER_LINDERA: &str = "lindera";

const FTS_DELETE_SQL: &str = "DELETE FROM nodes_fts WHERE rowid = ?";
const FTS_INSERT_SQL: &str = "INSERT INTO nodes_fts(rowid, name, qualified_name, file_path, signature, \
    identifier_tokens, doc_text) VALUES (?, ?, ?, ?, ?, ?, ?)";

/// Rows in the search index. `count(*)` on `nodes_fts` itself reads every
/// indexed text; `nodes_fts_docsize` has one small row for each.
pub(crate) fn fts_row_count(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT count(*) FROM nodes_fts_docsize", [], |row| {
            row.get(0)
        })?,
    )
}

pub(crate) fn set_fts_watermark_tx(tx: &Transaction<'_>, node_count: Option<i64>) -> Result<()> {
    let count = match node_count {
        Some(count) => count,
        None => {
            if table_exists(tx, "nodes_fts")? {
                fts_row_count(tx)?
            } else {
                0
            }
        }
    };
    let built_at = now_seconds()?.to_string();
    tx.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES (?, ?)",
        params![FTS_COUNT_KEY, count.to_string()],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES (?, ?)",
        params![FTS_BUILT_AT_KEY, built_at],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES (?, ?)",
        params![FTS_SEGMENTER_KEY, FTS_SEGMENTER_LINDERA],
    )?;
    Ok(())
}

pub(crate) fn fts_index_counts_tx(tx: &Transaction<'_>) -> Result<(i64, i64)> {
    let nodes_count: i64 = tx.query_row("SELECT count(*) FROM nodes", [], |row| row.get(0))?;
    let fts_count = if table_exists(tx, "nodes_fts")? {
        fts_row_count(tx)?
    } else {
        0
    };
    Ok((nodes_count, fts_count))
}

pub(crate) fn delete_fts_for_node_ids_tx(tx: &Transaction<'_>, node_ids: &[i64]) -> Result<()> {
    if node_ids.is_empty() || !table_exists(tx, "nodes_fts")? {
        return Ok(());
    }
    for node_id in node_ids {
        execute_cached(tx, FTS_DELETE_SQL, params![node_id])?;
    }
    Ok(())
}

pub(crate) fn delete_fts_for_file_paths_tx(
    tx: &Transaction<'_>,
    file_paths: &[String],
) -> Result<()> {
    if file_paths.is_empty() || !table_exists(tx, "nodes_fts")? {
        return Ok(());
    }
    for chunk in file_paths.chunks(450) {
        if chunk.is_empty() {
            continue;
        }
        let placeholders = std::iter::repeat_n("?", chunk.len())
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "SELECT n.id FROM nodes n \
             INNER JOIN nodes_fts fts ON fts.rowid = n.id \
             WHERE n.file_path IN ({placeholders})"
        );
        let mut stmt = tx.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(chunk), |row| {
            row.get::<_, i64>(0)
        })?;
        let mut node_ids = Vec::new();
        for row in rows {
            node_ids.push(row?);
        }
        delete_fts_for_node_ids_tx(tx, &node_ids)?;
    }
    Ok(())
}

/// The text is stored in the schema, which the parity snapshots compare, so
/// its spacing matters.
const FTS_CREATE_SQL: &str = "CREATE VIRTUAL TABLE nodes_fts USING fts5(
            name, qualified_name, file_path, signature, identifier_tokens, doc_text,
            tokenize='porter unicode61'
        )";

/// How many rows' texts are held at once while indexing.
const FTS_CHUNK_ROWS: usize = 2048;

/// A node as its FTS row is built from it.
struct FtsNode {
    rowid: i64,
    kind: String,
    name: String,
    qualified_name: String,
    file_path: String,
    line_start: Option<i64>,
    line_end: Option<i64>,
    signature: String,
    display_name: String,
}

/// The nodes `filter` selects (`WHERE ...` or empty), grouped by file.
fn fts_nodes_tx(
    tx: &Transaction<'_>,
    filter: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<FtsNode>> {
    let mut stmt = tx.prepare(&format!(
        "SELECT rowid, kind, name, qualified_name, file_path, line_start, line_end, signature, \
         extra FROM nodes {filter} ORDER BY file_path"
    ))?;
    let mut rows = stmt.query(params)?;
    let mut nodes = Vec::new();
    while let Some(row) = rows.next()? {
        let extra = parse_json_column(row.get(8)?)?;
        nodes.push(FtsNode {
            rowid: row.get(0)?,
            kind: row.get(1)?,
            name: row.get(2)?,
            qualified_name: row.get(3)?,
            file_path: row.get(4)?,
            line_start: row.get(5)?,
            line_end: row.get(6)?,
            signature: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
            display_name: extra
                .get("display_name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        });
    }
    Ok(nodes)
}

/// The `identifier_tokens` and `doc_text` of a node's FTS row.
fn node_fts_texts(
    sources: &mut SourceCache,
    repo_root: Option<&Path>,
    node: &FtsNode,
) -> (String, String) {
    let identifier_tokens = identifier_search_text([
        node.name.as_str(),
        &node.qualified_name,
        &node.file_path,
        &node.display_name,
    ]);
    let source_excerpt = read_node_source_excerpt(
        sources,
        repo_root,
        &node.kind,
        &node.file_path,
        node.line_start,
        node.line_end,
    );
    let structured_description = structured_code_reference_text(
        &node.kind,
        &node.name,
        &node.qualified_name,
        &node.file_path,
        &node.display_name,
        Some(&node.signature),
        &source_excerpt,
    );
    let doc_text = [
        node.display_name.as_str(),
        &structured_description,
        &source_excerpt,
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    (identifier_tokens, segment_japanese_fts_index(&doc_text))
}

/// Insert the FTS rows of `nodes` (grouped by file, so each source file is
/// read once), which must have none yet. Returns how many.
fn insert_fts_nodes_tx(
    tx: &Transaction<'_>,
    nodes: &[FtsNode],
    repo_root: Option<&Path>,
) -> Result<i64> {
    let mut insert = tx.prepare_cached(FTS_INSERT_SQL)?;
    for chunk in nodes.chunks(FTS_CHUNK_ROWS) {
        let files: Vec<&[FtsNode]> = chunk
            .chunk_by(|left, right| left.file_path == right.file_path)
            .collect();
        let texts: Vec<Vec<(String, String)>> = files
            .par_iter()
            .map(|file| {
                let mut sources = SourceCache::default();
                file.iter()
                    .map(|node| node_fts_texts(&mut sources, repo_root, node))
                    .collect()
            })
            .collect();
        for (node, (identifier_tokens, doc_text)) in chunk.iter().zip(texts.iter().flatten()) {
            insert.execute(params![
                node.rowid,
                node.name,
                node.qualified_name,
                node.file_path,
                node.signature,
                identifier_tokens,
                doc_text
            ])?;
        }
    }
    Ok(nodes.len() as i64)
}

pub(crate) fn sync_fts_for_file_paths_tx(
    tx: &Transaction<'_>,
    file_paths: &[String],
    repo_root: Option<&Path>,
) -> Result<i64> {
    if file_paths.is_empty() {
        return Ok(0);
    }
    delete_fts_for_file_paths_tx(tx, file_paths)?;
    let indexed = insert_fts_for_file_paths_tx(tx, file_paths, repo_root)?;
    set_fts_watermark_tx(tx, None)?;
    Ok(indexed)
}

/// Index the current nodes of `file_paths`, assuming they have no FTS rows yet.
///
/// For callers that just replaced those files' nodes (their old rows went with
/// the old node ids); the watermark is left to the caller.
pub(crate) fn insert_fts_for_file_paths_tx(
    tx: &Transaction<'_>,
    file_paths: &[String],
    repo_root: Option<&Path>,
) -> Result<i64> {
    if file_paths.is_empty() {
        return Ok(0);
    }
    if !table_exists(tx, "nodes_fts")? {
        tx.execute_batch(FTS_CREATE_SQL)?;
    }
    let mut indexed = 0_i64;
    for chunk in file_paths.chunks(450) {
        let filter = format!("WHERE file_path IN ({})", placeholder_list(chunk.len()));
        let nodes = fts_nodes_tx(tx, &filter, rusqlite::params_from_iter(chunk))?;
        indexed += insert_fts_nodes_tx(tx, &nodes, repo_root)?;
    }
    Ok(indexed)
}

/// Rebuild the FTS rows for specific node ids.
///
/// The per-node counterpart of [`sync_fts_for_file_paths_tx`], used by the
/// single-row upsert path where the file's other nodes must stay untouched.
pub(crate) fn upsert_fts_for_node_ids_tx(
    tx: &Transaction<'_>,
    node_ids: &[i64],
    repo_root: Option<&Path>,
) -> Result<i64> {
    if node_ids.is_empty() {
        return Ok(0);
    }
    if !table_exists(tx, "nodes_fts")? {
        tx.execute_batch(FTS_CREATE_SQL)?;
    }
    delete_fts_for_node_ids_tx(tx, node_ids)?;
    let mut indexed = 0_i64;
    for chunk in node_ids.chunks(450) {
        let filter = format!("WHERE rowid IN ({})", placeholder_list(chunk.len()));
        let nodes = fts_nodes_tx(tx, &filter, rusqlite::params_from_iter(chunk))?;
        indexed += insert_fts_nodes_tx(tx, &nodes, repo_root)?;
    }
    set_fts_watermark_tx(tx, None)?;
    Ok(indexed)
}

pub(crate) fn structured_code_reference_text(
    kind: &str,
    name: &str,
    qualified_name: &str,
    file_path: &str,
    display_name: &str,
    signature: Option<&str>,
    source_excerpt: &str,
) -> String {
    let mut parts = vec![
        format!("kind: {kind}"),
        format!("name: {name}"),
        format!("qualified: {qualified_name}"),
        format!("file: {}", file_path.replace('/', " ")),
    ];
    if !display_name.is_empty() {
        parts.push(format!("display: {display_name}"));
    }
    if let Some(signature) = signature.filter(|value| !value.is_empty()) {
        parts.push(format!("signature: {signature}"));
    }
    if !source_excerpt.is_empty() {
        parts.push(format!("source:\n{source_excerpt}"));
    }
    parts.join("\n")
}

pub(crate) fn rebuild_fts_index_tx(conn: &Connection, repo_root: Option<&Path>) -> Result<i64> {
    let tx = conn.unchecked_transaction()?;
    tx.execute_batch("DROP TABLE IF EXISTS nodes_fts")?;
    tx.execute_batch(FTS_CREATE_SQL)?;
    let nodes = fts_nodes_tx(&tx, "", [])?;
    let count = insert_fts_nodes_tx(&tx, &nodes, repo_root)?;
    set_fts_watermark_tx(&tx, Some(count))?;
    tx.commit()?;
    Ok(count)
}

pub(crate) fn fts_needs_rebuild_tx(tx: &Transaction<'_>) -> Result<bool> {
    let (nodes_count, fts_count) = fts_index_counts_tx(tx)?;
    if nodes_count != fts_count {
        return Ok(true);
    }
    if !table_exists(tx, "nodes_fts")? || nodes_count == 0 {
        return Ok(false);
    }
    let empty_generated: i64 = tx.query_row(
        "SELECT count(*) FROM nodes_fts \
         WHERE (identifier_tokens = '' OR identifier_tokens IS NULL) \
           AND (doc_text = '' OR doc_text IS NULL)",
        [],
        |row| row.get(0),
    )?;
    Ok(empty_generated > 0)
}
