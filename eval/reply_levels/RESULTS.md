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

## The other tools and the prompts (2026-12-25)

The same relay and model on dagayn 12.0.0, with nine questions
(`tasks_other_tools.json`). The rule was written down before the full runs:
per tool, adopt a changed reply or description only if exact answers do not
drop and the mean cost of that tool's questions does. The p-values are
uncorrected and most samples are 3 runs per arm, so one question's ratio is a
direction, not an estimate.

### Replies: JSON against text

With only dagayn and `Read`; every answer was exact.

| Tool | Question | Runs per arm | Mean cost, JSON to text |
|---|---|---|---|
| `refactor_tool` | every line a rename edits | 3 | $0.510 to $0.174 |
| `refactor_tool` | unused functions | 3 | $1.453 to $1.398 |
| `architecture_analysis_tool` | import cycles | 3 | $0.210 to $0.182 |
| `architecture_analysis_tool` | dependencies between crates | 3 | $0.141 to $0.131 |
| `flow_tool` | shortest call chain | 6 | $0.148 to $0.119 |
| (`query_graph_tool`) | handlers that reach a function | 3 | $0.587 to $0.555 |

- Adopted for the three tools. The rename is the one large saving: the
  JSON left out the names inside a multi-line `import (...)`, and the agents
  looked for them with 19 more calls; the text lists them, and they made 4.
- The last question was written for `flow_tool(mode="entry_points")`, but one
  of the six runs called it. It says nothing about that tool, so the text of
  `entry_points` was not measured.
- Most call chain runs cost about the same in both forms ($0.110 and $0.107);
  the means differ by a few dearer runs.
- No ratio is significant alone, and over the six questions of the first
  round the cost was 0.87x (p = 0.40).
- The first text for a call chain cost more than the JSON ($0.109 to $0.131,
  3 runs). It gained the line that says no shorter chain exists and was
  measured again with new runs, which the table shows.
- The relay is the prototype. The shipped code then answered every question
  but the unused functions, 3 runs each and later than the others: all 15
  exact, at $0.143 (rename), $0.139 (cycles), $0.135 (crates), $0.510
  (handlers), and $0.135 (call chain).

### Prompts: tool descriptions and server instructions

With every tool allowed; every answer was exact.

| Change | Runs per arm | Cost | Tokens | Requests |
|---|---|---|---|---|
| descriptions cut to half, and instructions as "question: tool" | 27 | 0.96x (p = 0.36) | 1.00x | 1.03x (p = 0.32) |
| the instructions alone | 36 | 1.00x (p = 0.98) | 1.07x (p = 0.051) | 1.07x (p = 0.017) |

Neither is adopted. Claude Code loads a tool's description only once the
agent picks it, so half the text saves little, and the instructions made
agents call `flow_tool` and `refactor_tool` more often without a cheaper
answer.

### Why agents check an answer again

The transcripts show four cases. The reasons are read from what the agents
said and did; their reasoning is not in the logs.

1. The answer has a hole, and the agent sees it (the rename without the
   multi-line imports).
2. The reply's scope differs from the question's. `dead_code` counted 55
   symbols it left out and left out others, such as properties, without a word;
   agents read its source to learn the filters and listed file after file.
3. The check is made in the same step as the call, or before it (every
   `Cargo.toml` read next to the overview). No reply can change that.
4. The answer is compared with another source, `grep` or a script.

The task prompt says "check with other tools if needed". Without that clause,
over seven questions with every tool, the calls to other tools went from 14.5
to 13.2 per round of questions and the cost stayed (0.99x, p = 0.74, 4 runs
per arm). The rule set beforehand asked for a third fewer to blame the prompt,
so the checking is mostly the model's own. With only dagayn and `Read` the
cost fell more (0.53x) but not significantly (p = 0.13, 3 runs per arm).

For case 2, `dead_code` now accounts for its whole scope: the unused symbols,
the ones left out though nothing names them, with their decorators and bases,
and the statement that every other name appears on another line. The same
build with and without that part:

| Tools | Runs per arm | Exact | Mean cost | dagayn calls | Other calls |
|---|---|---|---|---|---|
| dagayn and `Read` | 6 | 12/12 | $0.793 to $0.110 (0.20x, p = 0.002) | 36.8 to 1.8 | 2.7 to 0 |
| every tool | 8 | 16/16 | $0.173 to $0.154 (0.89x, p = 0.19) | 1.0 to 1.0 | 2.1 to 2.1 |

With every tool the agents write their own scan before they see the answer
(case 3), so the reply saves them little. This was one question on the
repository the reply was designed on.

The first run with every tool is void: parallel runs overwrote each other's
`/tmp/dead_scan.py`, and the new form looked 1.41x dearer. The repeat told
each run to make its own directory. The unused-functions question of the
earlier comparisons with every tool had the same collision; leaving it out
changes none of their conclusions.

## Structure and tests (2026-12-25)

Seven more questions (`tasks_structure_and_tests.json`), answer keys from
Python's `ast`: tests that reach a function, functions no test reaches, file
import cycles, dependencies against the Stable Dependencies Principle (SDP),
and distances from the main sequence (SAP), on dagayn 4.15.0; SDP on Scrapy
2.12.0, tests on Click 8.1.8, and unused functions on Rich 14.0.0, which no
reply was designed on. Every answer was exact.

With the replies as they were, 3 runs each:

| Question | dagayn and `Read` | Every tool |
|---|---|---|
| tests that reach a function (dagayn) | $0.256 | $0.245 |
| tests that reach a function (Click) | $0.171 | $0.156 |
| functions of a file no test reaches | $0.314 | $0.222 |
| file import cycles | $0.220 | $0.197 |
| SDP violations between directories | $1.018 | $0.196 |

Only SDP stood out. The agents were not checking an answer, they were
building one from 56 to 78 calls: no reply gave instability per directory.
The questions on tests were answered with `callers_of`, not `tests_for`, so
they say nothing about that pattern's reply.

`mode="stability"` lists the numbers and every dependency. Rule written
beforehand: adopt if, with dagayn and `Read`, exact answers hold and the cost
drops on all three questions, and with every tool the cost does not rise.

| Question | dagayn and `Read`, 3 runs per arm | Every tool, 4 runs per arm |
|---|---|---|
| SDP violations (dagayn) | $1.269 to $0.219 | $0.211 to $0.153 |
| SAP distances (dagayn) | $1.875 to $0.364 | $0.213 to $0.182 |
| SDP violations (Scrapy) | $1.376 to $0.440 | $0.249 to $0.164 |

p is 0.094 for each question at 3 runs and 0.030 at 4, about the least these
counts can give. All 21 runs used the mode. A first run of the new arm did not
advertise the mode, so none of its 21 runs used it; it was thrown away and
repeated right after, so the arms ran one after the other, not mixed.

The full accounting of `dead_code` held on Rich: $0.762 to $0.151 with dagayn
and `Read` (5 runs per arm), and no difference with every tool ($0.194 and
$0.192, 3 runs per arm).

## Which tests to run (2026-12-26)

Does an agent that is about to change a function need a pattern that lists the
tests that run it? Nine questions (`tasks_tests_to_run.json`), three each on
Click 8.1.8, Jinja 3.1.5, and Werkzeug 3.1.3, drawn at random from the
functions that 3 to 25 tests run. The answer keys are the tests that ran a line
of the function's body (`pytest --cov-context=test`).

First, `tests_for`'s own answers against the same coverage, for the functions
that 1 to 10 tests run (180, 342, and 472): the share where it named at least
one right test.

| | Click | Jinja | Werkzeug |
|---|---|---|---|
| `tests_for` rows, src-layout imports unresolved (12.0.0) | 0.02 | 0.04 | 0.07 |
| `tests_for` rows, imports resolved | 0.16 | 0.11 | 0.17 |
| rows and every test through callers, 4 hops | 0.43 | 0.27 | 0.59 |
| tests whose text has the function's name | 0.34 | 0.23 | 0.36 |

So the rewrite listed every reaching test, nearest first, grouped by the
caller it goes through, with the command to run. It was compared with a
`query_graph_tool` without the pattern. Rule written beforehand: keep it if,
with dagayn and `Read`, F1 rises by 0.03 at no more than 1.05x the cost, or the
cost is at most 0.90x with F1 within 0.02; and with every tool neither gets
worse. Otherwise remove the pattern.

| Condition | Runs per question and arm | F1 without, with | Cost with / without |
|---|---|---|---|
| dagayn and `Read` | 3 | 0.994, 0.998 | 0.97x (p = 0.46) |
| every tool | 2 | 1.000, 1.000 | 1.01x (p = 0.82) |

Neither condition was met, so the pattern was removed. All 45 runs
with it called it, and went on to read callers and tests as the runs without
it did; with a shell, 33 of the 36 runs of both arms ran pytest to find out. F1 was near its ceiling without the pattern, so only
the cost could have shown a gain.
