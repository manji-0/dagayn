use crate::{GraphError, Result};
use memmap2::MmapMut;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct CacheKey {
    db_path: String,
    provider: String,
    vector_bytes: usize,
}

/// `(epoch, generation)` from the `embeddings_generation` table.
type EmbeddingsVersion = (String, i64);

#[derive(Debug)]
struct CacheEntry {
    stamp_ns: u128,
    version: Option<EmbeddingsVersion>,
    matrix: Arc<EmbeddingMatrix>,
    last_used: Instant,
}

#[derive(Debug)]
struct EmbeddingMatrix {
    names: Vec<String>,
    dim: usize,
    rows: MappedRows,
}

/// The values of a matrix, in pages mapped for it alone. The system has them
/// back as soon as it is dropped; from the heap, macOS's allocator keeps a
/// freed block of this size, and the process would not shrink.
#[derive(Debug)]
struct MappedRows {
    pages: MmapMut,
    len: usize,
}

impl MappedRows {
    /// Room for `capacity` values. Pages take up memory once written.
    fn with_capacity(capacity: usize) -> Result<Self> {
        let bytes = capacity * std::mem::size_of::<f32>();
        let pages = MmapMut::map_anon(bytes.max(1)).map_err(|err| {
            GraphError::InvalidEmbedding(format!("no memory for {bytes} bytes of vectors: {err}"))
        })?;
        Ok(Self { pages, len: 0 })
    }

    /// The next `dim` values, for the caller to fill.
    fn push_row(&mut self, dim: usize) -> &mut [f32] {
        let start = self.len * std::mem::size_of::<f32>();
        let bytes = &mut self.pages[start..start + dim * std::mem::size_of::<f32>()];
        self.len += dim;
        // SAFETY: the slice bounds were checked above, the mapping starts at
        // a page and `start` is a multiple of 4, so it is aligned, and every
        // bit pattern is an `f32`.
        unsafe { std::slice::from_raw_parts_mut(bytes.as_mut_ptr().cast(), dim) }
    }
}

impl std::ops::Deref for MappedRows {
    type Target = [f32];

    fn deref(&self) -> &[f32] {
        // SAFETY: as in `push_row`; `len` values were handed out from it.
        unsafe { std::slice::from_raw_parts(self.pages.as_ptr().cast(), self.len) }
    }
}

/// How long a matrix stays in memory after its last search. It holds 4 KB per
/// node with 1024 dimensions, and an MCP server lives as long as its editor.
const MATRIX_IDLE_LIMIT: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Default)]
struct MatrixCache {
    entries: HashMap<CacheKey, CacheEntry>,
    /// A thread is waiting to drop the entries that go idle.
    sweeping: bool,
}

impl MatrixCache {
    /// Drop the matrices idle at `now`. Returns how long until the next of
    /// the others can be, or `None` when none is left.
    fn drop_idle(&mut self, now: Instant) -> Option<Duration> {
        let left = |entry: &CacheEntry| {
            MATRIX_IDLE_LIMIT.saturating_sub(now.saturating_duration_since(entry.last_used))
        };
        self.entries.retain(|_, entry| !left(entry).is_zero());
        self.entries.values().map(left).min()
    }
}

static EMBEDDING_SEARCH_CACHE: LazyLock<Mutex<MatrixCache>> = LazyLock::new(Mutex::default);

/// Run until the cache is empty; the next matrix loaded starts another.
fn sweep_idle_matrices() {
    loop {
        let wait = {
            let mut cache = EMBEDDING_SEARCH_CACHE
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let wait = cache.drop_idle(Instant::now());
            cache.sweeping = wait.is_some();
            wait
        };
        match wait {
            Some(wait) => std::thread::sleep(wait),
            None => return,
        }
    }
}

/// Search provider-partitioned embeddings using a native Rust cosine scan.
///
/// Vectors are stored by Python as native-endian float32 blobs. Rows are loaded
/// into a process-level normalized row-major matrix keyed by `(db_path,
/// provider)`. An unchanged db/wal mtime reuses it without touching SQLite; a
/// changed mtime reuses it too when the embeddings generation has not moved,
/// because most writes to the graph file never touch the vectors. A matrix not
/// searched for [`MATRIX_IDLE_LIMIT`] is dropped, and the next search reloads it.
pub fn embedding_search(
    db_path: impl AsRef<Path>,
    provider: &str,
    query_vec: &[f32],
    limit: usize,
) -> Result<Vec<(String, f32)>> {
    if limit == 0 || query_vec.is_empty() || provider.is_empty() {
        return Ok(Vec::new());
    }

    let query_norm = l2_norm(query_vec);
    if query_norm == 0.0 || !query_norm.is_finite() {
        return Ok(Vec::new());
    }
    let query = query_vec
        .iter()
        .map(|value| value / query_norm)
        .collect::<Vec<_>>();

    let vector_bytes = std::mem::size_of_val(query_vec);
    let matrix = load_embedding_matrix_cached(db_path.as_ref(), provider, vector_bytes)?;
    if matrix.names.is_empty() || matrix.dim != query.len() {
        return Ok(Vec::new());
    }

    let scores = matrix_scores(&matrix, &query);
    let top = top_k_scores(&scores, limit);

    Ok(top
        .iter()
        .map(|(row_idx, score)| (matrix.names[*row_idx].clone(), *score))
        .collect())
}

/// Load and cache the native embedding matrix for a provider without running a query.
pub fn embedding_search_prewarm(db_path: impl AsRef<Path>, provider: &str) -> Result<usize> {
    if provider.is_empty() {
        return Ok(0);
    }
    let db_path = db_path.as_ref();
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let (_, uniform_dim) = embedding_row_shape_hint(&conn, provider)?;
    let vector_bytes = uniform_dim
        .map(|dim| dim * std::mem::size_of::<f32>())
        .unwrap_or(0);
    let matrix = load_embedding_matrix_cached(db_path, provider, vector_bytes)?;
    Ok(matrix.names.len())
}

fn load_embedding_matrix_cached(
    db_path: &Path,
    provider: &str,
    vector_bytes: usize,
) -> Result<Arc<EmbeddingMatrix>> {
    let stamp_ns = db_stamp_ns(db_path);
    let key = CacheKey {
        db_path: db_path.to_string_lossy().into_owned(),
        provider: provider.to_owned(),
        vector_bytes,
    };
    let lock_cache = || {
        EMBEDDING_SEARCH_CACHE.lock().map_err(|err| {
            GraphError::InvalidEmbedding(format!("embedding cache lock poisoned: {err}"))
        })
    };

    let cached_version = {
        let mut guard = lock_cache()?;
        match guard.entries.get_mut(&key) {
            Some(entry) if entry.stamp_ns == stamp_ns => {
                entry.last_used = Instant::now();
                return Ok(entry.matrix.clone());
            }
            Some(entry) => entry.version.clone(),
            None => None,
        }
    };

    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.pragma_update(None, "mmap_size", 0_i64)?;
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    // One read transaction, so the version read describes the rows loaded.
    conn.execute_batch("BEGIN")?;
    let version = embeddings_version(&conn)?;

    if version.is_some() && version == cached_version {
        let mut guard = lock_cache()?;
        if let Some(entry) = guard.entries.get_mut(&key)
            && entry.version == version
        {
            entry.stamp_ns = stamp_ns;
            entry.last_used = Instant::now();
            return Ok(entry.matrix.clone());
        }
    }

    // Drop the stale matrix before loading its replacement so the two are not
    // resident at once (searches already holding it keep their own `Arc`).
    lock_cache()?.entries.remove(&key);
    let matrix = Arc::new(load_embedding_matrix(&conn, provider, vector_bytes)?);
    let mut guard = lock_cache()?;
    let entry = guard.entries.entry(key).or_insert_with(|| CacheEntry {
        stamp_ns,
        version,
        matrix: matrix.clone(),
        last_used: Instant::now(),
    });
    let matrix = entry.matrix.clone();
    if !guard.sweeping {
        guard.sweeping = std::thread::Builder::new()
            .name("dagayn-idle-vectors".to_string())
            .spawn(sweep_idle_matrices)
            .is_ok();
    }
    Ok(matrix)
}

fn embeddings_version(conn: &Connection) -> Result<Option<EmbeddingsVersion>> {
    let has_table = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'embeddings_generation'",
            [],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !has_table {
        return Ok(None);
    }
    Ok(conn
        .query_row(
            "SELECT epoch, generation FROM embeddings_generation WHERE id = 1",
            [],
            |row| <(String, i64)>::try_from(row),
        )
        .optional()?)
}

fn load_embedding_matrix(
    conn: &Connection,
    provider: &str,
    vector_bytes: usize,
) -> Result<EmbeddingMatrix> {
    let has_embeddings = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type IN ('table', 'view') AND name = 'embeddings'",
            [],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !has_embeddings {
        return Ok(EmbeddingMatrix {
            names: Vec::new(),
            dim: 0,
            rows: MappedRows::with_capacity(0)?,
        });
    }

    // Every vector of the provider: at least the ones read below, in the same
    // read transaction.
    let (row_count, value_count) = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(length(vector)), 0) / 4 FROM embeddings WHERE provider = ?",
        params![provider],
        |row| {
            Ok((
                row.get::<_, i64>(0)? as usize,
                row.get::<_, i64>(1)? as usize,
            ))
        },
    )?;
    let mut stmt = if vector_bytes > 0 {
        conn.prepare(
            "SELECT qualified_name, vector FROM embeddings WHERE provider = ? AND length(vector) = ?",
        )?
    } else {
        conn.prepare("SELECT qualified_name, vector FROM embeddings WHERE provider = ?")?
    };
    let mut rows = if vector_bytes > 0 {
        stmt.query(params![provider, vector_bytes as i64])?
    } else {
        stmt.query(params![provider])?
    };
    let mut names = Vec::with_capacity(row_count);
    let mut values = MappedRows::with_capacity(value_count)?;
    let mut dim = None;

    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        let blob: Vec<u8> = row.get(1)?;
        let row_dim = blob_dim(&blob)?;
        if row_dim == 0 {
            continue;
        }
        match dim {
            Some(expected) if expected != row_dim => continue,
            None => dim = Some(row_dim),
            _ => {}
        }

        write_normalized(&blob, values.push_row(row_dim));
        names.push(name);
    }

    Ok(EmbeddingMatrix {
        names,
        dim: dim.unwrap_or(0),
        rows: values,
    })
}

fn embedding_row_shape_hint(conn: &Connection, provider: &str) -> Result<(usize, Option<usize>)> {
    let (count, min_len, max_len): (i64, Option<i64>, Option<i64>) = conn.query_row(
        "SELECT COUNT(*), MIN(length(vector)), MAX(length(vector)) FROM embeddings WHERE provider = ?",
        params![provider],
        |row| <(_, _, _)>::try_from(row),
    )?;
    let uniform_dim = match (min_len, max_len) {
        (Some(min_len), Some(max_len))
            if min_len == max_len && min_len >= 0 && min_len % 4 == 0 =>
        {
            Some((min_len / 4) as usize)
        }
        _ => None,
    };
    Ok((count.max(0) as usize, uniform_dim))
}

fn blob_dim(blob: &[u8]) -> Result<usize> {
    if !blob.len().is_multiple_of(4) {
        return Err(GraphError::InvalidEmbedding(format!(
            "embedding vector blob length {} is not divisible by 4",
            blob.len()
        )));
    }
    Ok(blob.len() / 4)
}

fn write_normalized(blob: &[u8], row: &mut [f32]) {
    let mut norm_sq = 0.0;
    for (value, chunk) in row.iter_mut().zip(blob.as_chunks::<4>().0) {
        *value = f32::from_ne_bytes(*chunk);
        norm_sq += *value * *value;
    }

    let norm = norm_sq.sqrt();
    if norm == 0.0 || !norm.is_finite() {
        row.fill(0.0);
    } else {
        let inv_norm = 1.0 / norm;
        for value in row {
            *value *= inv_norm;
        }
    }
}

fn matrix_scores(matrix: &EmbeddingMatrix, query: &[f32]) -> Vec<f32> {
    let rows = matrix.names.len();
    let dim = matrix.dim;
    if rows == 0 || dim == 0 {
        return Vec::new();
    }

    // For large matrices the computation is memory-bandwidth-bound and benefits
    // from parallel row chunks. Small matrices are fastest with the simple
    // SIMD-per-row loop to avoid rayon scheduling overhead.
    if rows * dim >= 16_000_000 {
        let mut scores = vec![0.0_f32; rows];
        matrix_scores_parallel(matrix, query, &mut scores);
        return scores;
    }

    let mut scores = Vec::with_capacity(rows);
    for row_idx in 0..rows {
        let start = row_idx * dim;
        let row = &matrix.rows[start..start + dim];
        scores.push(dot(row, query));
    }
    scores
}

#[inline(never)]
fn matrix_scores_parallel(matrix: &EmbeddingMatrix, query: &[f32], scores: &mut [f32]) {
    use rayon::prelude::*;
    const CHUNK_ROWS: usize = 64;

    let dim = matrix.dim;
    scores
        .par_chunks_mut(CHUNK_ROWS)
        .enumerate()
        .for_each(|(chunk_idx, chunk)| {
            let row_start = chunk_idx * CHUNK_ROWS;
            for (offset, score) in chunk.iter_mut().enumerate() {
                let row_idx = row_start + offset;
                let start = row_idx * dim;
                let row = &matrix.rows[start..start + dim];
                *score = dot(row, query);
            }
        });
}

fn l2_norm(values: &[f32]) -> f32 {
    dot(values, values).sqrt()
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn dot(left: &[f32], right: &[f32]) -> f32 {
    // SAFETY: `dot_neon` only performs in-bounds unaligned loads over slices
    // checked by its loop condition, then handles the scalar remainder.
    unsafe { dot_neon(left, right) }
}

#[cfg(target_arch = "aarch64")]
unsafe fn dot_neon(left: &[f32], right: &[f32]) -> f32 {
    unsafe {
        use std::arch::aarch64::{vaddvq_f32, vdupq_n_f32, vfmaq_f32, vld1q_f32};

        let len = left.len().min(right.len());
        let mut i = 0;
        let mut acc0 = vdupq_n_f32(0.0);
        let mut acc1 = vdupq_n_f32(0.0);
        let mut acc2 = vdupq_n_f32(0.0);
        let mut acc3 = vdupq_n_f32(0.0);

        while i + 16 <= len {
            let a0 = vld1q_f32(left.as_ptr().add(i));
            let b0 = vld1q_f32(right.as_ptr().add(i));
            let a1 = vld1q_f32(left.as_ptr().add(i + 4));
            let b1 = vld1q_f32(right.as_ptr().add(i + 4));
            let a2 = vld1q_f32(left.as_ptr().add(i + 8));
            let b2 = vld1q_f32(right.as_ptr().add(i + 8));
            let a3 = vld1q_f32(left.as_ptr().add(i + 12));
            let b3 = vld1q_f32(right.as_ptr().add(i + 12));
            acc0 = vfmaq_f32(acc0, a0, b0);
            acc1 = vfmaq_f32(acc1, a1, b1);
            acc2 = vfmaq_f32(acc2, a2, b2);
            acc3 = vfmaq_f32(acc3, a3, b3);
            i += 16;
        }

        while i + 4 <= len {
            let a = vld1q_f32(left.as_ptr().add(i));
            let b = vld1q_f32(right.as_ptr().add(i));
            acc0 = vfmaq_f32(acc0, a, b);
            i += 4;
        }

        let mut sum = vaddvq_f32(acc0) + vaddvq_f32(acc1) + vaddvq_f32(acc2) + vaddvq_f32(acc3);
        while i < len {
            sum += *left.get_unchecked(i) * *right.get_unchecked(i);
            i += 1;
        }
        sum
    }
}

#[cfg(target_arch = "x86_64")]
#[inline]
fn dot(left: &[f32], right: &[f32]) -> f32 {
    if std::is_x86_feature_detected!("avx") {
        // SAFETY: AVX support is checked at runtime; the implementation only
        // performs in-bounds unaligned loads and scalar remainder handling.
        unsafe { dot_avx(left, right) }
    } else {
        // SAFETY: SSE is guaranteed on x86_64; the implementation only
        // performs in-bounds unaligned loads and scalar remainder handling.
        unsafe { dot_sse(left, right) }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn dot_avx(left: &[f32], right: &[f32]) -> f32 {
    unsafe {
        use std::arch::x86_64::{
            _mm256_add_ps, _mm256_loadu_ps, _mm256_mul_ps, _mm256_setzero_ps, _mm256_storeu_ps,
        };

        let len = left.len().min(right.len());
        let mut i = 0;
        let mut acc0 = _mm256_setzero_ps();
        let mut acc1 = _mm256_setzero_ps();
        let mut acc2 = _mm256_setzero_ps();
        let mut acc3 = _mm256_setzero_ps();

        while i + 32 <= len {
            let a0 = _mm256_loadu_ps(left.as_ptr().add(i));
            let b0 = _mm256_loadu_ps(right.as_ptr().add(i));
            let a1 = _mm256_loadu_ps(left.as_ptr().add(i + 8));
            let b1 = _mm256_loadu_ps(right.as_ptr().add(i + 8));
            let a2 = _mm256_loadu_ps(left.as_ptr().add(i + 16));
            let b2 = _mm256_loadu_ps(right.as_ptr().add(i + 16));
            let a3 = _mm256_loadu_ps(left.as_ptr().add(i + 24));
            let b3 = _mm256_loadu_ps(right.as_ptr().add(i + 24));
            acc0 = _mm256_add_ps(acc0, _mm256_mul_ps(a0, b0));
            acc1 = _mm256_add_ps(acc1, _mm256_mul_ps(a1, b1));
            acc2 = _mm256_add_ps(acc2, _mm256_mul_ps(a2, b2));
            acc3 = _mm256_add_ps(acc3, _mm256_mul_ps(a3, b3));
            i += 32;
        }

        while i + 8 <= len {
            let a = _mm256_loadu_ps(left.as_ptr().add(i));
            let b = _mm256_loadu_ps(right.as_ptr().add(i));
            acc0 = _mm256_add_ps(acc0, _mm256_mul_ps(a, b));
            i += 8;
        }

        let acc = _mm256_add_ps(_mm256_add_ps(acc0, acc1), _mm256_add_ps(acc2, acc3));
        let mut lanes = [0.0_f32; 8];
        _mm256_storeu_ps(lanes.as_mut_ptr(), acc);
        let mut sum = lanes.iter().sum::<f32>();
        while i < len {
            sum += *left.get_unchecked(i) * *right.get_unchecked(i);
            i += 1;
        }
        sum
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse")]
unsafe fn dot_sse(left: &[f32], right: &[f32]) -> f32 {
    unsafe {
        use std::arch::x86_64::{
            _mm_add_ps, _mm_loadu_ps, _mm_mul_ps, _mm_setzero_ps, _mm_storeu_ps,
        };

        let len = left.len().min(right.len());
        let mut i = 0;
        let mut acc0 = _mm_setzero_ps();
        let mut acc1 = _mm_setzero_ps();
        let mut acc2 = _mm_setzero_ps();
        let mut acc3 = _mm_setzero_ps();

        while i + 16 <= len {
            let a0 = _mm_loadu_ps(left.as_ptr().add(i));
            let b0 = _mm_loadu_ps(right.as_ptr().add(i));
            let a1 = _mm_loadu_ps(left.as_ptr().add(i + 4));
            let b1 = _mm_loadu_ps(right.as_ptr().add(i + 4));
            let a2 = _mm_loadu_ps(left.as_ptr().add(i + 8));
            let b2 = _mm_loadu_ps(right.as_ptr().add(i + 8));
            let a3 = _mm_loadu_ps(left.as_ptr().add(i + 12));
            let b3 = _mm_loadu_ps(right.as_ptr().add(i + 12));
            acc0 = _mm_add_ps(acc0, _mm_mul_ps(a0, b0));
            acc1 = _mm_add_ps(acc1, _mm_mul_ps(a1, b1));
            acc2 = _mm_add_ps(acc2, _mm_mul_ps(a2, b2));
            acc3 = _mm_add_ps(acc3, _mm_mul_ps(a3, b3));
            i += 16;
        }

        while i + 4 <= len {
            let a = _mm_loadu_ps(left.as_ptr().add(i));
            let b = _mm_loadu_ps(right.as_ptr().add(i));
            acc0 = _mm_add_ps(acc0, _mm_mul_ps(a, b));
            i += 4;
        }

        let acc = _mm_add_ps(_mm_add_ps(acc0, acc1), _mm_add_ps(acc2, acc3));
        let mut lanes = [0.0_f32; 4];
        _mm_storeu_ps(lanes.as_mut_ptr(), acc);
        let mut sum = lanes.iter().sum::<f32>();
        while i < len {
            sum += *left.get_unchecked(i) * *right.get_unchecked(i);
            i += 1;
        }
        sum
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[inline]
fn dot(left: &[f32], right: &[f32]) -> f32 {
    dot_scalar(left, right)
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
fn dot_scalar(left: &[f32], right: &[f32]) -> f32 {
    let mut sum0 = 0.0;
    let mut sum1 = 0.0;
    let mut sum2 = 0.0;
    let mut sum3 = 0.0;
    let mut left_chunks = left.chunks_exact(4);
    let mut right_chunks = right.chunks_exact(4);
    for (left_chunk, right_chunk) in (&mut left_chunks).zip(&mut right_chunks) {
        sum0 += left_chunk[0] * right_chunk[0];
        sum1 += left_chunk[1] * right_chunk[1];
        sum2 += left_chunk[2] * right_chunk[2];
        sum3 += left_chunk[3] * right_chunk[3];
    }
    let mut sum = sum0 + sum1 + sum2 + sum3;
    for (left_value, right_value) in left_chunks.remainder().iter().zip(right_chunks.remainder()) {
        sum += left_value * right_value;
    }
    sum
}

fn top_k_scores(scores: &[f32], limit: usize) -> Vec<(usize, f32)> {
    let k = limit.min(scores.len());
    if k == 0 {
        return Vec::new();
    }

    if k <= 64 && k.saturating_mul(16) < scores.len() {
        return top_k_scores_small(scores, k);
    }

    let mut indexed = scores.iter().copied().enumerate().collect::<Vec<_>>();
    if k == indexed.len() {
        indexed.sort_unstable_by(|left, right| compare_score_desc(left.1, right.1));
    } else {
        indexed.select_nth_unstable_by(k, |left, right| compare_score_desc(left.1, right.1));
        indexed[..k].sort_unstable_by(|left, right| compare_score_desc(left.1, right.1));
        indexed.truncate(k);
    }
    indexed
}

fn top_k_scores_small(scores: &[f32], k: usize) -> Vec<(usize, f32)> {
    let mut top: Vec<(usize, f32)> = Vec::with_capacity(k);
    let mut min_pos = 0;
    for (idx, score) in scores.iter().copied().enumerate() {
        if top.len() < k {
            top.push((idx, score));
            if top.len() == k {
                min_pos = min_score_position(&top);
            }
            continue;
        }

        if score
            .partial_cmp(&top[min_pos].1)
            .is_some_and(|ordering| ordering == Ordering::Greater)
        {
            top[min_pos] = (idx, score);
            min_pos = min_score_position(&top);
        }
    }
    top.sort_unstable_by(|left, right| compare_score_desc(left.1, right.1));
    top
}

fn min_score_position(values: &[(usize, f32)]) -> usize {
    let mut min_pos = 0;
    for idx in 1..values.len() {
        if values[idx]
            .1
            .partial_cmp(&values[min_pos].1)
            .is_some_and(|ordering| ordering == Ordering::Less)
        {
            min_pos = idx;
        }
    }
    min_pos
}

fn compare_score_desc(left: f32, right: f32) -> Ordering {
    right.partial_cmp(&left).unwrap_or(Ordering::Equal)
}

fn db_stamp_ns(db_path: &Path) -> u128 {
    let mut stamp = file_mtime_ns(db_path);
    for sibling in wal_siblings(db_path) {
        stamp = stamp.max(file_mtime_ns(&sibling));
    }
    stamp
}

fn wal_siblings(db_path: &Path) -> [PathBuf; 2] {
    let raw = db_path.as_os_str().to_string_lossy();
    [
        PathBuf::from(format!("{raw}-wal")),
        PathBuf::from(format!("{raw}-shm")),
    ]
}

fn file_mtime_ns(path: &Path) -> u128 {
    path.metadata()
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|mtime| mtime.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_db_path(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("dagayn-{name}-{nonce}.db"))
    }

    fn encode_vector(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_ne_bytes())
            .collect::<Vec<_>>()
    }

    fn seed_embeddings(db_path: &Path, rows: &[(&str, &[f32], &str)]) {
        let conn = Connection::open(db_path).expect("open temp db");
        conn.execute_batch(
            "CREATE TABLE embeddings (
                qualified_name TEXT NOT NULL,
                vector BLOB NOT NULL,
                text_hash TEXT NOT NULL,
                provider TEXT NOT NULL DEFAULT 'unknown',
                PRIMARY KEY (qualified_name, provider)
            );",
        )
        .expect("create embeddings table");
        for (name, vector, provider) in rows {
            conn.execute(
                "INSERT INTO embeddings (qualified_name, vector, text_hash, provider) VALUES (?, ?, 'h', ?)",
                params![name, encode_vector(vector), provider],
            )
            .expect("insert embedding row");
        }
    }

    #[test]
    fn native_embedding_search_returns_top_k() {
        let db_path = temp_db_path("top-k");
        seed_embeddings(
            &db_path,
            &[
                ("best", &[1.0, 0.0], "fake"),
                ("other", &[0.0, 1.0], "fake"),
                ("ignored-provider", &[1.0, 0.0], "other"),
            ],
        );

        let results = embedding_search(&db_path, "fake", &[1.0, 0.0], 2).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0, "best");
        assert!((results[0].1 - 1.0).abs() < 1e-6);
        assert_eq!(results[1].0, "other");

        let _ = std::fs::remove_file(db_path);
    }

    fn add_generation_table(db_path: &Path) {
        let conn = Connection::open(db_path).expect("open temp db");
        conn.execute_batch(
            "CREATE TABLE embeddings_generation (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                epoch TEXT NOT NULL,
                generation INTEGER NOT NULL
            );
            INSERT INTO embeddings_generation VALUES (1, 'e', 0);",
        )
        .expect("create generation table");
    }

    fn top_name(db_path: &Path) -> String {
        embedding_search(db_path, "fake", &[1.0, 0.0], 1).unwrap()[0]
            .0
            .clone()
    }

    fn touch_db(db_path: &Path, sql: &str) {
        std::thread::sleep(std::time::Duration::from_millis(20));
        Connection::open(db_path)
            .expect("open temp db")
            .execute_batch(sql)
            .expect("write temp db");
    }

    #[test]
    fn native_embedding_cache_survives_writes_that_leave_the_generation() {
        let db_path = temp_db_path("generation-reuse");
        seed_embeddings(
            &db_path,
            &[("a", &[1.0, 0.0], "fake"), ("b", &[0.0, 1.0], "fake")],
        );
        add_generation_table(&db_path);
        assert_eq!(top_name(&db_path), "a");

        // Swap the vectors without bumping the generation, then make an
        // unrelated write: the cached matrix must still answer.
        touch_db(
            &db_path,
            "UPDATE embeddings SET qualified_name = 'tmp' WHERE qualified_name = 'a';
             UPDATE embeddings SET qualified_name = 'a' WHERE qualified_name = 'b';
             UPDATE embeddings SET qualified_name = 'b' WHERE qualified_name = 'tmp';
             CREATE TABLE unrelated (x INTEGER);",
        );
        assert_eq!(top_name(&db_path), "a");

        touch_db(
            &db_path,
            "UPDATE embeddings_generation SET generation = generation + 1;",
        );
        assert_eq!(top_name(&db_path), "b");

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn native_embedding_cache_reloads_on_mtime_without_generation_table() {
        let db_path = temp_db_path("generation-missing");
        seed_embeddings(
            &db_path,
            &[("a", &[1.0, 0.0], "fake"), ("b", &[0.0, 1.0], "fake")],
        );
        assert_eq!(top_name(&db_path), "a");

        touch_db(
            &db_path,
            "UPDATE embeddings SET qualified_name = 'tmp' WHERE qualified_name = 'a';
             UPDATE embeddings SET qualified_name = 'a' WHERE qualified_name = 'b';
             UPDATE embeddings SET qualified_name = 'b' WHERE qualified_name = 'tmp';",
        );
        assert_eq!(top_name(&db_path), "b");

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn matrices_are_dropped_once_idle_for_the_limit() {
        let start = Instant::now();
        let entry = |last_used| CacheEntry {
            stamp_ns: 0,
            version: None,
            matrix: Arc::new(EmbeddingMatrix {
                names: Vec::new(),
                dim: 0,
                rows: MappedRows::with_capacity(0).unwrap(),
            }),
            last_used,
        };
        let key = |db_path: &str| CacheKey {
            db_path: db_path.to_string(),
            provider: "fake".to_string(),
            vector_bytes: 8,
        };
        let minute = Duration::from_secs(60);
        let mut cache = MatrixCache::default();
        cache.entries.insert(key("old"), entry(start));
        cache.entries.insert(key("recent"), entry(start + minute));

        assert_eq!(
            cache.drop_idle(start + minute),
            Some(MATRIX_IDLE_LIMIT - minute)
        );
        assert_eq!(cache.entries.len(), 2);
        assert_eq!(cache.drop_idle(start + MATRIX_IDLE_LIMIT), Some(minute));
        assert!(cache.entries.contains_key(&key("recent")));
        assert_eq!(cache.drop_idle(start + MATRIX_IDLE_LIMIT + minute), None);
        assert!(cache.entries.is_empty());
    }

    #[test]
    fn native_embedding_search_handles_empty_inputs() {
        let db_path = temp_db_path("empty-inputs");
        seed_embeddings(&db_path, &[("best", &[1.0, 0.0], "fake")]);

        assert!(
            embedding_search(&db_path, "fake", &[1.0, 0.0], 0)
                .unwrap()
                .is_empty()
        );
        assert!(
            embedding_search(&db_path, "fake", &[0.0, 0.0], 5)
                .unwrap()
                .is_empty()
        );
        assert!(
            embedding_search(&db_path, "missing", &[1.0, 0.0], 5)
                .unwrap()
                .is_empty()
        );
        assert_eq!(embedding_search_prewarm(&db_path, "fake").unwrap(), 1);

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn native_embedding_search_skips_wrong_length_blobs() {
        let db_path = temp_db_path("bad-blob");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE embeddings (
                qualified_name TEXT NOT NULL,
                vector BLOB NOT NULL,
                text_hash TEXT NOT NULL,
                provider TEXT NOT NULL DEFAULT 'unknown',
                PRIMARY KEY (qualified_name, provider)
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO embeddings (qualified_name, vector, text_hash, provider) VALUES ('bad', x'000102', 'h', 'fake')",
            [],
        )
        .unwrap();
        drop(conn);

        let results = embedding_search(&db_path, "fake", &[1.0], 1).unwrap();
        assert!(results.is_empty());

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn native_embedding_search_filters_mismatched_dimensions() {
        let db_path = temp_db_path("mixed-dim");
        seed_embeddings(
            &db_path,
            &[
                ("four-dim", &[1.0, 0.0, 0.0, 0.0], "fake"),
                (
                    "eight-dim",
                    &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    "fake",
                ),
            ],
        );

        let four_dim_hits = embedding_search(&db_path, "fake", &[1.0, 0.0, 0.0, 0.0], 5).unwrap();
        assert_eq!(four_dim_hits.len(), 1);
        assert_eq!(four_dim_hits[0].0, "four-dim");

        let eight_dim_hits = embedding_search(
            &db_path,
            "fake",
            &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            5,
        )
        .unwrap();
        assert_eq!(eight_dim_hits.len(), 1);
        assert_eq!(eight_dim_hits[0].0, "eight-dim");

        let _ = std::fs::remove_file(db_path);
    }
}
