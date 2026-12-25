# What an agent workflow over dagayn's tools is

<!-- constrained-by ./ANALYSIS-TOOL-STRATEGY.md#tool-tiers -->
<!-- constrained-by ./ANALYSIS-TOOL-STRATEGY.md#selection-rules-for-new-analyses -->
<!-- constrained-by ../COMMANDS.md#mcp-tools -->

## Question

The four TARGET notes ([review](./REVIEW-TOOL-TARGET.md#target-contract),
[architecture](./ARCHITECTURE-TOOL-TARGET.md#target-contract),
[flow](./FLOW-TOOL-TARGET.md#target-contract),
[refactor](./REFACTOR-TOOL-TARGET.md#target-contract)) each fixed what one
tool answers. None of them fixed what happens *between* calls: how an agent
gets from the first call to a confirmed answer, and what every response owes
it to take the next step. Does the default surface support one workflow an
agent can follow, and what should it be?

Verdict: **the tools answer their own questions, but the seams between
them cost an agent calls, context, and guesses.** The drill-down modes the
skills send agents to return 300K–480K characters whatever `detail_level`
says; "what to call next" is spelled in seven fields across five shapes;
one reason code is attached to every reply on a fresh graph; and an
ambiguous name costs a round trip with no hint of how to retry. This note
defines the workflow, the response contract that carries it, the evidence,
and the order of work.

Status: accepted ([decisions](#decisions-2026-10-07)); steps 1–9 are
done, step 10 is in progress (see the [order of work](#order-of-work)).

## Target contract

> An agent reaches a confirmed answer by **orient → locate → read → trace
> → judge → confirm**, and every Tier 1 response carries what the next
> phase needs: one `next` list of runnable calls, an answer that fits its
> budget at every `detail_level`, and caveats only where they change how
> this answer reads. New behaviour is a field or a mode, never a new tool.

The phases:

| Phase | Question | Tool | Leaves the agent with |
|---|---|---|---|
| Orient | Can I trust the graph, and where do I start? | `get_minimal_context_tool` (`ensure_graph_tool` when it says so) | `sync.state`, and `next` built from the task |
| Locate | Which node is this? | `semantic_search_nodes_tool` | one `qualified_name` |
| Read | What does it do? | `query_graph_tool(source_of)` | the live span |
| Trace | What reaches it, and what does it reach? | `query_graph_tool` (`callers_of`, `callees_of`, `tests_for`, `docs_for`), `flow_tool(entry_points)` | the nodes worth reading next |
| Judge | What must I check that I cannot see? | `review_tool(changes)`, `architecture_analysis_tool(overview)`, `refactor_tool(suggest)` | `findings`, each with a place |
| Confirm | Is the claim true? | `source_of` on each finding's place; a test or a reproduction | a claim at the right [trust tier](../LLM-OPTIMIZED-REFERENCE.md) |

A task enters at the phase it needs: a review starts at Judge, a bug at
Locate, a rename at Trace. After an edit the loop closes at Judge again
(`review_tool(mode="changes")`).

Consequences of that sentence:

- **One `next` field.** Every Tier 1 response has `next`: at most three
  `{tool, args, why}` items whose `args` are complete JSON the agent can
  pass unchanged (a `qualified_name`, not "the chosen node"). It replaces
  `recommended_action`, `next_tool_suggestions`, `next_action`,
  `exactness.next_action`, `next_drill_downs`, and `_hints`, which move
  behind `detail_level="verbose"` for one release, listed in
  `deprecated_fields`. `guidance[].action` stays, as each guidance item's
  own description ([decisions](#decisions-2026-10-08)). An empty `next` means the answer
  is complete.
- **A budget per level, for every mode.** `minimal` fits in 8K characters
  (about 2K tokens) and `standard` in 32K, for any input; what does not fit
  is counted (`omitted`, `truncated`, `total`), never dropped silently.
  The budget covers every field, `missingness` included.
- **Caveats that discriminate.** Graph-wide health lives in
  `get_minimal_context_tool`. Other tools carry a `missingness` item only
  when it limits *this* answer, and per-item caveats of one kind are one
  item with a count. A reason code present on every reply of a healthy
  graph is dropped or recalibrated, by the same rule that removed the
  review risk score.
- **Ambiguity names its retry.** `status="ambiguous"` returns the
  candidates (non-test first) and a `next` with one call per candidate,
  `target` set to its `qualified_name`. Where at most five nodes carry
  the name, `query_graph_tool` (but `source_of`) answers each in
  `answers` instead, and `next` holds only the full calls for the
  answers it cut ([decisions](#decisions-2026-11-05)).
- **Counts agree.** A response states one number for one thing:
  `summary`, `result_count`, and any `counts` match.
- **One source of truth for the workflow.** The phases live in one
  section of `docs/LLM-OPTIMIZED-REFERENCE.md`; the skills, the generated
  instruction files (`dagayn/skills/instructions.py`), and the MCP server
  instructions quote or point at it, and a test fails when they drift.

## Evidence: the current output

Measured on this repository at `c8797b7d` (16,986 nodes, `commit_synced`)
with `dagayn tool`, the same implementation the MCP server runs.

### Size

| Call | `detail_level` | Characters |
|---|---|---|
| `get_minimal_context_tool` | — | 1,073 |
| `semantic_search_nodes_tool`, limit 5 | `standard` / `minimal` | 6,076 / 5,073 |
| `query_graph_tool callers_of` (qualified) | `standard` | 5,637 |
| `flow_tool entry_points` (qualified) | `standard` | 5,633 |
| `review_tool changes`, `base=HEAD~3` | `standard` / `minimal` | 36,327 / 8,320 |
| `review_tool impact`, `base=HEAD~3` | `standard` / `minimal` | 304,048 / 302,203 |
| `review_tool context`, `base=HEAD~3` | `standard` | 479,434 |
| `architecture_analysis_tool overview` | `minimal` | 7,046 |
| `refactor_tool suggest` | `minimal` | 9,642 |

The Judge tools fit their budgets since their redesigns. The drill-downs
they point at do not: `impact` at `minimal` is 302K characters, 245K of it
`missingness`, which holds 587 `low_confidence_cross_artifact_bridge`
items, one per Markdown mention (README translations, `GEMINI.md`) of a
changed symbol. `context` is 371K of `context`; its `_truncation` caps the
node lists at 300 but not the text. The debug and review skills send an
agent to both "when the blast radius is still unclear".

In `semantic_search_nodes_tool`, `minimal` saves 1K of 6K: the
`embedding_health` and `answerability` blocks are the same at every level.

### Next step

| Tool | Fields that say what to call next |
|---|---|
| `get_minimal_context_tool` | `recommended_action` (prose), `next_tool_suggestions` (names) |
| `semantic_search_nodes_tool` | `next_action`, `exactness.next_action`, `guidance[].action`, `_hints.next_steps`: the same step four times |
| `query_graph_tool` | `next_action`, `guidance[].action`; no `_hints` |
| `review_tool` | `_hints.next_steps`, `next_drill_downs` |
| `flow_tool`, `architecture_analysis_tool`, `refactor_tool` | `_hints.next_steps` |

None of them carries arguments: "fetch live source for the chosen
qualified_name" leaves the agent to fill the target in. The orient call
names tools (`["review_tool", "flow_tool", "query_graph_tool"]`), not
calls.

### Caveats

Every reply above carries the full `answerability` block (about 540
characters, including the unlabelled tuple `[373, 553, 11194, 1737,
0.0006]`) and a medium-severity `stale_derived_structures` item ("claims
should be treated as graph-limited"). It fires because
`unassigned_nodes > 0` (`crates/dagayn-tools/src/answerability.rs`): 2,718
non-File nodes have no community, among them 967 functions, 619 tests,
and 832 Markdown nodes. The graph matches HEAD; the item fires on every
call and so tells the agent nothing.

### Ambiguity

`callers_of make_response` returns `status="ambiguous"` with the Rust and
Python candidates and no next step. `flow_tool entry_points` on the same
name returns the same candidates with three generic hints
("see the architecture overview"), none of them the retry.

### Counts

`callers_of dagayn/tools/_common.py::make_response` says "Found 11
result(s)" and `result_count: 11`; its `guidance` claims "returned 13
related node(s)" with `counts.result_count: 13`.

## Decisions (2026-10-07)

- The target contract goes ahead in the order of work below, starting
  with the drill-down budgets.
- The seven old next-step fields stay behind `detail_level="verbose"`,
  listed in `deprecated_fields`, for one release, as the review and flow
  fields did.
- Budgets: `minimal` 8K characters, `standard` 32K, counted on compact
  JSON as the MCP transport sends it; `verbose` is outside the contract.
  A tool may keep a cap of its own at `verbose` (`impact` keeps its 32K:
  without it one call on this repository was 1.5M characters).
- An ambiguous target is not answered per candidate: the reply names
  the retries in `next` and runs nothing.

## Decisions (2026-10-08)

- `_hints` goes behind `verbose` whole: its `warnings` repeat
  `missingness` codes and its `related` is nearly always empty.
- `guidance[].action` stays, as each guidance item's own description;
  `next` is the list to run.
- Later the same day: below `verbose` a reply drops what is diagnosis or
  restatement. `_runtime`, `called_subtool`, the whole of `guidance` (its
  claim is `summary`, its counts the reply's own, its caveats
  `missingness`, its action `next`), and search's `embedding_health` go
  to `verbose`; `_repo` keeps only `repo_root`. This replaces the
  decision above to keep `guidance` in the default reply.

## Decisions (2026-11-05)

- A `query_graph_tool` target that at most five nodes carry, exactly or
  respelled (`(*T).M` for `T.M`), is answered for each of them (#307),
  which replaces the 2026-10-07 decision that an
  ambiguous target runs nothing. In G9, 12 first calls named a method
  without its type or path and needed one more request (about 24.5K
  tokens) to resend it; the per-candidate answers of those calls are 3.6K
  to 5.5K characters. The reply keeps `status="ambiguous"`,
  `result_count: 0`, `results: []`, and `candidates`, and adds `answers`:
  per candidate its `target`, `result_count`, `results_complete`, and at
  most 20 `detail_level="minimal"` rows, each the start of the direct
  query's rows. No answer is given as the answer for the name.
- Twenty rows answer G9's methods whole (0 to 3 callers for kong
  `IsBool`, 17 and 18 for testify `(*Assertions).True` and `.False`); a
  name with more (testify `assert/assertions.go::Contains`, 50 callers)
  shows twenty and is cut. A reply over its level's budget halves the
  rows until it fits. `next` holds the full call for each cut answer.
- `source_of` is not answered per candidate: a row is a whole span, so
  the row cap does not bound it. More than five matches keep the list
  and the retries.
- Search hits that only look like the name (no node carries it) are not
  answered: answering for loosely related nodes is the wrong guess the
  issue rules out. They keep the list and the retries.

## Decisions (2026-12-24)

<!-- derived-from ../../eval/reply_levels/RESULTS.md -->

- Below `verbose`, `query_graph_tool` and `semantic_search_nodes_tool` answer
  an MCP client in text: the summary, then rows grouped by file, each with
  the source line that backs it. Of five levels measured with Opus 5.6 this
  one cost least (0.63x the cost of the JSON). Fewer characters without the
  source line cost more, because agents opened the files to check; the first
  five rows alone cost more, because they asked again
  ([results](../../eval/reply_levels/RESULTS.md)).
- Rows are what an answer is for, so they go last: over its budget a reply
  drops the source lines first. A `minimal` query is answered from
  `standard`'s rows, which fit as text where the JSON cut them.
- A source line is shown only where it still names the target. After an edit
  the graph's line number may point elsewhere, and then only the number is
  shown.
- `next` is shown where the answer is empty, cut, or ambiguous. After a whole
  answer agents made few of the calls it offered.
- `structuredContent` and the output schema go with the JSON: Claude Code
  shows the model `structuredContent` when there is one, not the text.
- `review_tool` and `ensure_graph_tool` follow the same rule. In 322 recorded
  calls they were 70% of all reply characters, most of it sentences repeated
  per finding, test names next to the command that runs them, and file lists
  given three times. The recorded replies rendered as text are 85% and 94%
  shorter. A finding that names a broken place keeps every place and gains its
  source line. What this does to a whole task was not measured.
- The JSON stays the tools' contract. `detail_level="verbose"`, errors,
  `not_found`, `dagayn tool`, and Python callers get it unchanged.
- `flow_tool`, `architecture_analysis_tool`, and `refactor_tool` follow the
  same rule (2026-12-25). `refactor_tool` is text at `verbose` too, because
  agents asked for every edit that way. A rename also lists the lines that
  have the name and are not edits: without them agents searched for what the
  graph had missed.
- A reply that leaves something out names it or says what holds for the rest.
  `dead_code` lists the symbols a decorator or a base class may use and says
  that every other name appears elsewhere. With only dagayn and `Read` the
  same answer then cost 0.20x, because agents no longer looked for what had
  been left out.
- The tool descriptions and the server instructions stay as they were.
  Shorter ones did not make an answer cheaper
  ([measurement](../../eval/reply_levels/RESULTS.md#prompts-tool-descriptions-and-server-instructions)).

## Evaluation

Three gates, all in `crates/dagayn-tools/tests/tools/reply_contract.rs`, run in CI on
fixtures the tests build.

- **Contract check**: `every_reply_names_calls_that_answer_and_fits_its_budget`.
  26 calls across the six tools, their modes, and their levels, on a
  fixture with a 120-file change. Fails on a reply over its level's
  budget, a reply without `next` or with more than three calls, a call
  without a `why`, or a call (but a shell command) that answers with an
  error, an ambiguity, or a missing node: making each call is what shows
  its `args` complete and its targets real. Counts that disagree are
  held by `query_graph_counts_one_row_per_node_everywhere`.
- **Follow-the-next traces**: `following_next_reaches_the_answer`. From
  the first call of a task, following `next[0]` (but a shell command)
  must reach the answer within six calls: a symptom ("debug why main
  fails") reaches `callers_of app.py::main`; an ambiguous name of two
  candidates is answered for each in the first reply, with an empty
  `next`, and an ambiguous `source_of` answers on its first retry; a review of an untested addition reaches the
  `untested_change` finding. Call counts and sizes are not gated beyond
  the six-call limit and the contract check's budgets.
- **Discrimination**: `a_fresh_graph_raises_no_caveats`. On a graph that
  matches its commit, no reply of the six tools carries a medium or high
  caveat about the graph (staleness, derived structures, another commit,
  unindexed edits, an older extractor, unresolved bridges).

## Order of work

1. **Done:** budget the drill-downs. `impact` folds its low-confidence
   bridges into one `missingness` item with a `count` and three
   `examples` (the full list stays in `low_confidence_bridges`, which the
   budget trims). `context` caps source at 16K bytes below `verbose`
   (120K at `verbose`, as before) and halves its nested lists
   (`context.graph.edges` first) until the reply fits; the output budget
   now reads `a.b.c` paths and merges into an existing `_truncation`.
   On this repository with `base=HEAD~3` (compact characters):

   | Call | Before | After |
   |---|---|---|
   | `impact`, `minimal` | 302,203 | 6,423 |
   | `impact`, `standard` | 304,048 | 23,775 |
   | `context`, `standard` | 479,434 | 32,202 |

   `tests/tools.rs::review_context_fits_its_budget_below_verbose` holds
   `context` to the budget; the contract check over every mode moves to
   step 6. The halving is blunt (`context` keeps 4 of 954 changed nodes
   and one clipped file): which nodes are worth the budget is a question
   for step 4's `next`, which can point at them instead.
2. Recalibrate the caveats.
   - **Done:** the 2,718 unassigned nodes are real: all of them sit in
     files changed since the last full post-process, which an
     incremental update does not re-cluster. The code is right; its
     audience was wrong. `missing_flows`, `missing_communities`, their
     `_table` variants, and `stale_derived_structures` are `missingness`
     only on answers read from communities or stored flows (the legacy
     community and analysis modes of `architecture_analysis_tool`, and
     `flow_tool` `list` / `get`); `graph_health.reason_codes` still
     reports them. In the MCP snapshots 69 items went, nothing else
     changed.
   - **Done:** `answerability` leaves the six Tier 1 analysis tools
     below `detail_level="verbose"` (`"full"` for `query_graph_tool`) and
     every error; `get_minimal_context_tool` keeps it as `graph_health`.
     One filter in `dagayn_tools::call` and its Python twin
     `summary_at_verbose_only` (the MCP wrappers and the Python search)
     do it, so no tool body changed. The overview's unit map no longer
     copies the community report's derived-structure gaps. In the
     snapshots 75 files lost only `answerability` and derived-structure
     items. On this repository (compact characters, `minimal`): search
     5,073 → 3,630, `callers_of` 4,368 (it had a compact block already),
     architecture overview 7,046 → 5,143.
   - Found while measuring: `review_tool(mode="changes")` at `minimal`
     is 20,888 characters with `base=HEAD~3` once the diff spans 75
     snapshot files; its budget is 32K at every level. The contract check
     in step 6 holds it to 8K.
3. **Done:** ambiguity. `query_graph_tool` and `flow_tool`
   (`entry_points`) order candidates production code first and answer
   with `next`, the first three as calls (`crates/dagayn-tools/src/next.rs`
   builds them, the first piece of step 4's builder). A retry keeps the
   arguments that shape the answer (`pattern`, `depth`, `mode`, `limit`,
   `detail_level`) only where they differ from the default, so it reads
   the same whichever server filled the defaults in. `flow_tool`'s
   `_hints` now name the retries instead of the architecture overview.
   On this repository `callers_of make_response` returns the two calls
   to make, one per `make_response`. The two resolvers stay separate:
   `query_graph_tool` falls back to fuzzy hits when no name matches,
   which `flow_tool` should not.
4. `next`.
   - **Done:** every Tier 1 reply has `next`
     (`crates/dagayn-tools/src/next.rs`; `[]` where nothing follows, added
     in `dagayn_tools::call` and `summary_at_verbose_only`).
     `get_minimal_context_tool` starts the workflow (`ensure_graph_tool`
     first on an empty or drifted graph; a review, the search for the
     task's text, the overview, or refactor findings); search reads its
     first hits (a file's `file_summary`); `query_graph_tool` reads what
     it found, or who calls a span it read; `flow_tool` reads the entry
     points; review, architecture, and refactor make their first findings
     runnable (a `tests_to_run` command as `{"tool": "shell"}`). The
     Python search builds the same list. Arguments at their defaults are
     left out.
   - **Done:** the earlier fields go behind `verbose`
     ([decisions](#decisions-2026-10-08)). `dagayn_tools::seal_reply`
     (and its Python twin, now idempotent so a reply Rust sealed passes
     through Python unchanged) drops `next_action`,
     `exactness.next_action`, `next_drill_downs`, `next_tool_suggestions`,
     and `_hints` below `verbose` and names the ones present in
     `deprecated_fields` at `verbose`. `get_minimal_context_tool` has no
     `verbose`, so its `recommended_action` and `next_tool_suggestions`
     go now, as its `top_flows` did; what only they said moved into
     `why` (a queued repair) or `next`. Two things only the old fields
     said moved into `next` first: a transitive query stopped at its
     `depth` puts the same call at `depth=6` first, and a rename preview
     names `apply_refactor_tool` with `dry_run`. In the snapshots 82
     files changed, and nothing but these fields. On this repository
     `get_minimal_context_tool` went from 976 to 804 characters and
     search at `minimal` from 4,005 to 3,569.
5. **Done:** counts. Below `full`, `query_graph_tool` folds a node's
   edges into one row, and `guidance` counted the edges before the fold:
   `callers_of make_response` said 11 rows and 13 nodes. `guidance` now
   counts the rows; `full`, which lists one row per edge, still counts
   edges, consistently with its own `result_count`.
6. Eval.
   - **Done:** the contract check,
     `tests/tools/reply_contract.rs::every_reply_names_calls_that_answer_and_fits_its_budget`:
     26 calls across the six tools and their levels on a fixture with a
     120-file change, each reply held to its budget and to at most three
     `next` calls, and every call it names (but a shell command) made and
     required to answer without an error, an ambiguity, or a missing
     node. It found five replies over budget, all from lists of paths a
     long diff repeats (`changed_files`, `unmapped_changed_files`,
     `change_file_sources`, `source_snippets_omitted`), and two levels
     with no budget at all (`context` and `affected_flows` below
     `verbose`). The paths are now trimmed first; `minimal` and
     `standard` share `MINIMAL_BUDGET` / `STANDARD_BUDGET`, 250 tokens
     under 8K and 32K characters for what a reply adds after trimming;
     `query_graph_tool` at `minimal` went from 16K to 8K. On this
     repository with `base=HEAD~3` every reply fits (`changes` at
     `minimal` 18,291 → 7,209, `context` 47,770 → 30,906), and all 21
     calls the replies name answered `ok`.
   - **Done:** the follow-the-next traces and the discrimination check
     (see [Evaluation](#evaluation)), as tests beside the contract check
     rather than a separate harness: they need no thresholds file, since
     each task either reaches its answer or fails. The first run of the
     traces failed: `get_minimal_context_tool` searched for the whole
     task, and search requires a query's most selective word, so "debug
     why main fails" searched for "fails" and found nothing. The search
     call now drops the words that route the task and the words that say
     how to work (`why`, `fails`, `please`), searching for "main". The
     discrimination check passed on its first run, which step 2 had
     made true.
   - Not covered: a Python-side dispatcher error reached through
     `dagayn tool` (not MCP) still carries `answerability`; the contract
     is the MCP surface's.
7. **Done:** one source of truth. `dagayn/skills/workflow.py` holds the
   phases and the `next` rule, as `trust.py` holds the trust tiers; the
   `workflow` section of `docs/LLM-OPTIMIZED-REFERENCE.md` (with the reply
   contract: arguments, budgets, `missingness`, the deprecated fields),
   the installed instructions (`_CLAUDE_MD_SECTION`, refreshed in
   `AGENTS.md` and `GEMINI.md`) carry it verbatim, and
   `tests/test_skills.py::test_workflow_is_written_once` fails when a copy
   drifts. Skills carry no copy (2026-10-10): the instructions load it in
   every session, so a copy in a skill was read twice. The instructions
   dropped the tool table, which restated the tool descriptions, and the
   trust tiers, which skills carry where a judgment is made and
   `get_docs_section_tool(section_name="trust")` has in full. The MCP server instructions name `next` and
   the `workflow` section in two sentences, inside the default
   descriptions' 8,500-character budget.
8. **Done (10.0.0):** the next-step fields `verbose` still carried, and the
   hint engine that built `_hints`, are removed; the contract test checks
   every Tier 1 reply at its default level and at `verbose` for them.
9. **Done:** the envelope. `dagayn_tools::trim_envelope` (and its
   Python twin) applies the decision of 2026-10-08 below `verbose` and
   to every `get_minimal_context_tool` reply; search accepts
   `detail_level="verbose"` natively. The MCP text was already minified
   JSON on every path, so the size went down only by fields. On this
   repository (compact characters): search at `minimal` 3,569 → 2,075,
   `flow_tool entry_points` 4,175 → 3,236, `source_of` 3,076 → 2,421,
   `get_minimal_context_tool` 804 → 734. The parity tests compared the
   reply text only when `_runtime` was absent; they now compare it as
   JSON, since serde_json sorts nested keys and Python does not. A
   review at `minimal` also stops computing the score-first summary it
   no longer shows (1.93 s → 1.72 s on this repository).
10. Round trips. Two pre-registered runs (dagayn-video `experiment_cc9`,
    Claude Opus 5.5, and `experiment_cc9_haiku`, Claude Haiku 5.5; Claude
    Code headless, dagayn 9.0.0, five questions about dagayn 4.15.0, ten
    runs per question with and without the MCP server) found every reply
    within its budget (Opus: max 5,227 characters) and the resident cost at
    +525 tokens, yet whole-task tokens at 1.29× (Opus) and 1.26× (Haiku)
    of no MCP server, with correctness unchanged. The extra tokens are
    turns, not reply size: every turn re-reads the conversation, and the
    agent with dagayn took one or two more (Claude Code loads tool
    descriptions on demand through `ToolSearch`, then calls dagayn). Haiku
    followed "Start every task with get_minimal_context_tool" in all 50
    runs, calling dagayn twice where Opus called it once; it asked
    `query_graph_tool` for `detail_level="full"` in 22 of 37 calls, exactly
    the replies over 8K characters; and after a complete `importers_of` it
    widened the answer by hand to dynamic imports. The changes:
    - **Done:** the MCP instructions and `get_minimal_context_tool`'s
      description send an agent there when the task names no node or file,
      or the graph may be stale, instead of before every task.
    - **Done:** `query_graph_tool`'s description says what each
      `detail_level` keeps and that a complete list never needs `"full"`.
    - **Done:** a closed `callers_of`, `callees_of`, `importers_of`, or
      `imports_of` answer (nothing cut by the budget or the depth, no
      unresolved endpoints) ends its `summary` with "No (direct) caller the
      graph records is missing" and names what static parsing cannot see
      (`tests/tools/query_graph.rs::a_closed_answer_says_it_is_the_whole_answer`).
    - **Done:** `eval/run_agent_tokens_eval.py` measures the whole task:
      tokens, turns, dagayn calls, and replies over 8K characters for two
      dagayn builds (or one and none) on the same questions, with an
      optional gate on the token ratio. It needs the `claude` CLI, so it
      is a manual gate (Haiku: about 1 USD per 100 runs).
    - **Measured** (dagayn-video `experiment_e5_haiku`, pre-registered;
      this build against 9.0.0, Claude Haiku 5.5, ten runs per question):
      `detail_level="full"` calls 28 → 0; runs calling
      `get_minimal_context_tool` 49 → 34 of 50; dagayn calls per run −0.28
      (Holm p = 0.010); whole-task tokens 0.91× (Holm p = 0.057, not
      significant); turns unchanged. The 17 replies still over 8K
      characters were all `standard`, the default. Haiku still loads
      `get_minimal_context_tool` together with the task's tool in one
      `ToolSearch` (9 of 9 on a question that names its function), so the
      wording alone did not remove the habit.
    - **Done:** the instructions name the task's tools first and
      `get_minimal_context_tool` last, as the case for a task that names no
      node or file. Measured against the build before it (dagayn-video
      `experiment_e6_haiku`, pre-registered, Claude Haiku 5.5): runs calling
      it 28 → 10 of 50 (Holm p = 0.0012; on the questions that name their
      node, 15 → 0), exact matches 44 → 45, whole-task tokens 1.11× (not
      significant).
    - **Rejected:** `query_graph_tool` at `minimal` by default. In the same
      experiment the replies over 8K characters stayed (19 → 20): Haiku
      asked for `standard` explicitly in 35 of 42 calls, and for `minimal`
      in none, against 15 under the current description. The description
      steers the choice more than the default does.
    - Open: none of the three measured changes moved whole-task tokens
      significantly. On these five questions an agent without dagayn needs
      two or three shell calls, so the next measurement needs questions
      that cost it many round trips.
    - Measured on heavier questions (dagayn-video `experiment_e1_haiku`,
      pre-registered: transitive importers, Markdown dependencies both
      ways, and directory cycles in this repository at 8c2414a; Claude
      Haiku 5.5): whole-task tokens 1.16× of no MCP server, time 1.03×, F1
      +0.006, none significant. An agent without dagayn wrote one script
      and answered in five to seven turns. `importers_of(depth=6)`
      answered both transitive-import questions in one call; with no
      forward transitive pattern, the question "what does this plan depend
      on" cost twice the tokens. The rows of `importers_of` / `imports_of`
      do not say whether a Markdown edge is a link or a directive, though
      the edge records it (`markdown_import_kind`).
    - **Done:** the closed-answer sentence follows the target's language;
      on Markdown it says that links and dependency directives both count
      instead of naming Python's dynamic imports.
    - **Done:** `imports_of` takes `depth` and walks forward; Markdown
      import rows carry `import_kind` (`directive` / `link`), and an
      `import_kind` argument follows one kind during the walk. On the
      heavier questions' target, the directive-only `importers_of` on
      `docs/USAGE.md` matches the answer key (36 of 36) in one call, and the
      directive-only forward walk from the agent workflow plan finds 22 of
      23 (the 23rd is a directive placed mid-section in
      `docs/COMMANDS.md`, which the Markdown policy does not record).
      `callees_of` still has no `depth`.
    - **Measured** against the build before it on the same five questions
      (dagayn-video `experiment_e7_haiku`, pre-registered, Claude Haiku
      5.5): on the forward question 8 of 10 runs called
      `imports_of(depth=6, import_kind="directive")`, and its median turns
      fell from 25 to 9 and tokens from 354k to 240k; over all five
      questions tokens 0.89× (Holm p = 0.29, not significant), F1
      unchanged. That forward question still costs more than an agent
      without dagayn (185k): the agent re-checks the graph's answer.
    - **Measured** what the re-checks buy (dagayn-video
      `experiment_e8_haiku`, pre-registered): telling the agent it may use
      dagayn's answer as it is cut tokens and time to 0.78× (Holm p =
      0.051) and made it faster than an agent without dagayn (0.79×, Holm p
      = 0.027), but exact matches fell from 48 to 35 of 50. The misses were
      where the graph counts by another rule than the question: an import a
      lazy-export table names (`dagayn/cli/__init__.py`), and a directive
      placed mid-section. Not adopted. The re-checks were repairing exactly
      those rows.
    - **Done:** rows of such Python imports carry `import_kind:
      "lazy_export"` (and `import_kind="lazy_export"` selects them), so an
      agent can check the rows that follow another rule instead of the
      whole answer; the closed-answer sentence on Python imports no longer
      says imports by string are never edges.
    - **Measured** "check only the marked rows" (dagayn-video
      `experiment_e9_haiku`, pre-registered): no gain against checking as
      needed (tokens 0.92×, exact 40 vs 47); not adopted. Replies at
      `minimal` dropped `import_kind`, now kept (and a merged row that is
      both a link and a directive names both). Agents that saw
      `lazy_export` read the file and kept the row, a fair reading of a
      question that never said how run-time imports count: the remaining
      gap is between the question's rule and the graph's, which a mark can
      show but not settle.
    - **Done:** settle it from both sides. `architecture_analysis_tool(mode=
      "import_cycles")` answers the directory-cycle question agents had
      been scripting; `import_kind="statement"` follows only import
      statements; a directive that opens a line anywhere in a section is
      recorded.
    - **Measured** with the questions worded to the graph's rules
      (dagayn-video `experiment_e10_haiku`, pre-registered): agents with
      and without dagayn both got 49 of 50 exact, so the accuracy gap of
      earlier runs was mostly the questions' wording. Every cycle run
      called `import_cycles` (10 of 10 exact; 0.65× the tokens and 0.56×
      the time of no dagayn on that question), but over all five
      questions dagayn cost 1.31× the tokens of no dagayn (Holm p =
      0.008). Most of it was one question: `importers_of(depth=6)` at
      `minimal` returned 22 of 89 rows with an empty `next`, and half the
      runs walked the graph one hop at a time (38 to 58 calls).
    - **Done:** a cut list says so in its summary (`Showing 22 of 89
      rows`), and at `minimal` its `next` starts with the same call at
      `detail_level="standard"`.
    - **Measured** (dagayn-video `experiment_e11_haiku`, pre-registered):
      agents followed that `next`, and the hop-by-hop walks stopped (E2 runs
      over 20 calls: 5 of 10 before, 0 of 10 after), but tokens did not fall
      against the version without it (1.09×, Holm p = 0.85) and stayed above
      no dagayn (1.40×, Holm p = 0.0006) at equal accuracy. Given the whole
      list, agents checked its rows one by one (median 5 to 8 checks on the
      two import questions), each turn carrying the long reply. Agents
      without dagayn answered the same questions with one `ast` script.
      What is left is the re-checking itself; telling agents they may use
      the answer as it is has not been measured on questions worded to the
      graph's rules.
    - **Measured** on Rust, where no short script answers (dagayn-video
      `experiment_e12_haiku`, pre-registered, answer key from
      rust-analyzer's SCIP index): five caller and dependent questions on
      `crates/`. Agents with dagayn were faster (0.71× the time, Holm p =
      0.0006; 0.64× without one outlier run) at equal accuracy (48 vs 47
      exact); tokens 0.85× (Holm p = 0.043), but 0.88× and not significant
      without that run. Agents without dagayn read and grepped, or renamed
      the method and ran `cargo check` to find callers from the errors.
      dagayn's Rust answers were short where agents had to re-check:
      method calls whose receiver is a struct field (`node.file_path.as_str()`)
      are not edges (method caller recall 0.72 across the workspace), a
      reference by full path (`crate::architecture::Snapshot`) is not an
      import, and the closed-answer sentence still said nothing the graph
      records was missing.
    - **Done:** a method call's receiver typed from a field's declared
      type across files; full-path references counted as file dependencies
      (`import_kind: "path"`); a cut answer lists the files of every row
      (`files`); the Rust closed-answer sentence says which calls are not
      edges.
    - **Measured** (dagayn-video `experiment_e13_haiku`, pre-registered,
      same five Rust questions): against no dagayn, tokens 0.74× and time
      0.61× (both Holm p = 0.0003) at equal accuracy; against the version
      before the fixes, tokens 0.83× (Holm p = 0.038). Most of it came
      from the transitive question, where every run got `files` (tokens
      0.50× of the version without), and from field receivers (0.68×).
    - **Measured** on TypeScript (dagayn-video `experiment_e14_haiku`,
      Hono `src/`, answer key from the TypeScript checker): agents with
      dagayn were faster (0.79× the time, Holm p = 0.0003), tokens not
      different, and 5 fewer exact matches; 9 of their 11 misses only added
      files outside `src/` that the graph's answers (whole repository)
      listed. TypeScript method receivers were not part of the fixes
      (`c.req.text()` on an untyped callback parameter found 1 of 7).
    - **Done:** `path_prefix` on query answers; TypeScript calls on a
      parameter with no type typed by the one repository class that has
      every member the function uses on it (`member_shape`); a member name
      the standard objects also have is no longer bound by name alone (Hono
      method-call precision 0.72 to 0.95, recall 0.67 to 0.70).
    - **Measured** (dagayn-video `experiment_e15_haiku`, pre-registered):
      against no dagayn, time 0.65× (Holm p = 0.0003) at equal accuracy
      (44 vs 44 exact), tokens not different; against the version before
      these fixes, no difference on any measure. Most misses on both sides
      still added files outside `src/`; agents passed `path_prefix` in 12
      of 100 runs.
    - **Next:** make the scope visible where agents look (the instructions,
      or `files` grouped by top directory); Rust loop variables and closure
      parameters.

## Touch points

- Code: `crates/dagayn-tools/src/hints.rs`, `answerability.rs`,
  `context.rs`, `review.rs`, `query.rs`, `search.rs`, `flow.rs`,
  `entry_points.rs`, `arch_tool.rs`, `refactor.rs`, `lib.rs`;
  `crates/dagayn-graph/src/maintenance.rs`; `dagayn/tools/_common.py`;
  `dagayn/skills/instructions.py`.
- Docs: `docs/LLM-OPTIMIZED-REFERENCE.md`, `docs/COMMANDS.md`,
  `docs/USAGE.md`, `skills/*/SKILL.md`, the MCP server instructions.
- Earlier plan: [the remediation plan's shared guidance contract](./DAGAYN-FEATURE-INTERFACE-REMEDIATION-PLAN.md#step-1-shared-guidance-contract)
  added `guidance` items and `missingness`; this note keeps their claim
  and evidence and replaces their `action` with `next`.
