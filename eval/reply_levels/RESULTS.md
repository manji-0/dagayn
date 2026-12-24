# How far a reply can be cut before the agent pays for it

<!-- derived-from ../../docs/plans/AGENT-WORKFLOW-TARGET.md#target-contract -->

Run on 2026-12-24 with Claude Opus 5.6 (`--effort medium`, Claude Code
2.1.358) on dagayn 11.3.0. Exploratory: nothing was registered beforehand,
and the p-values are uncorrected.

## Question

A shorter reply saves its own tokens. A reply that is too short costs another
request, and every request reads the whole conversation again. Which level of
detail costs the least for a whole task?

## Levels

A relay between Claude Code and `dagayn serve` rewrote each reply. The graph,
the tools, and their descriptions were the same.

| Level | Reply |
|---|---|
| full | 11.3.0's reply, unchanged |
| dedupe | JSON without empty, constant, and repeated fields |
| lean | text: rows grouped by file, with line numbers; every row `standard` has, even when `minimal` was asked |
| evidence | lean, and the source line behind each row (the call, or the declaration) |
| skeletal | the count and the first five rows; the rest on a second call |

## Tasks

`tasks.json` holds four questions on dagayn 4.15.0 (918ed60f) with
`rename.patch` committed on top: the direct callers of `_get_store` (36), two
levels of callers of `find_sdp_violations` (10), five functions found from
descriptions, and the callers a partial rename broke (9). The answers come
from Python's `ast`, not from dagayn.

## Results

With only dagayn and `Read` (80 runs, 16 per level), against `full`:

| Level | Exact | dagayn characters per run | Tokens | Cost | Requests |
|---|---|---|---|---|---|
| full | 16/16 | 30,131 | 1.00x | 1.00x | 5.19 |
| dedupe | 16/16 | 20,838 | 0.86x (p = 0.004) | 0.78x (p = 0.001) | 5.00 |
| lean | 16/16 | 7,413 | 0.80x (p = 0.001) | 0.75x (p < 0.001) | 4.94 |
| **evidence** | 16/16 | 11,634 | **0.72x (p < 0.001)** | **0.63x (p < 0.001)** | **4.69** |
| skeletal | 16/16 | 8,086 | 0.97x (p = 0.71) | 0.80x (p = 0.025) | 5.94 |

- `evidence` sends more than `lean` and costs less (cost 0.85x, p = 0.045):
  the runs opened 3.7 files or spans to check rows, against 5.8.
- `skeletal` makes more requests than `lean` (1.18x, p = 0.002), which spends
  what it saved.
- Of the 225 `next` calls the `full` replies offered, over both conditions, 32
  were made.

With every tool (40 runs, 8 per level) all answers were exact too, and the
differences shrink: cost 0.89x for `lean` (p = 0.002), 0.92x for `evidence`
(p = 0.035). The agents checked with `grep` and `ast` scripts next to the
dagayn call, whatever it returned.

## Limits

One Python repository, four questions, short sessions, one model. Every answer
was exact, so this measures cost, not accuracy. In a long session a request
reads more, which should count against `skeletal` more than measured here.
The relay's `evidence` is the prototype of
[what shipped](../../docs/plans/AGENT-WORKFLOW-TARGET.md#decisions-2026-12-24),
not the same code; the shipped version was not measured this way.

p-values are two-sided permutation tests (2,000 shuffles within each question)
on the mean log ratio. `results/` holds one row per run.
