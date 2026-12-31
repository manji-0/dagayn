# Changelog

All notable changes to `dagayn` are documented here.

## Unreleased

## 13.0.1 — 2026-12-31

### Changed

- A build, a large update, and a review of many files read each Rust crate's
  module tree once instead of once per group of files. A full build takes 12%
  fewer CPU cycles on this repository and 25% fewer on a larger Rust one.
- A worktree's inherited graph is a copy-on-write clone on filesystems that
  have them (APFS, Btrfs, XFS): it takes up only the pages the worktree goes on
  to change, instead of a second copy of the whole file.
- An MCP server gives back the memory of its search vectors when no search has
  used them for five minutes: 111 MB down to 11 MB on a graph of 25,629
  vectors. The next search reads them again, which took 0.16 seconds there.

## 13.0.0 — 2026-12-26

### Added

- `architecture_analysis_tool(mode="stability")` lists Ca, Ce, and
  instability of every declared unit, directory, or file (`scope_kind`), its
  abstractness and distance from the main sequence, and every dependency
  between them, those against the Stable Dependencies Principle marked. Its
  imports are the ones `import_cycles` counts.
- `dagayn report` writes an HTML page of structural health: each directory's,
  file's, or package's stability against its test density, abstractness
  against instability, dependencies against stability, and import cycles.
  `--coverage` takes an LCOV file; without it, test density is an estimate from
  the call graph.

### Changed

- **Breaking:** `query_graph_tool` no longer has `pattern="tests_for"`. Its
  rows were the tests `callers_of` already lists, or tests chosen by a similar
  name, and a rewrite of it did not help agents
  ([measurement](eval/reply_levels/RESULTS.md)). Use `callers_of`, with
  `depth` for the tests that go through its callers. `review_tool`'s
  `untested_change` and `tests_to_run` are unchanged, and `dagayn: tests`
  comments still count there.
- **Breaking:** over MCP, `flow_tool`, `architecture_analysis_tool`, and
  `refactor_tool` answer in text instead of JSON, without `structuredContent`
  or an output schema: a call path as one line per call with the calling
  line, an import cycle as `a -> b -> a`, units and dependencies a line each,
  a rename as every edited line by file.
  `detail_level="verbose"` still returns the JSON of
  `architecture_analysis_tool`; `flow_tool` and `refactor_tool` have theirs
  only in `dagayn tool` ([measurement](eval/reply_levels/RESULTS.md)).
- A rename preview lists the other lines that have the old name
  (`name_elsewhere`), which the edits leave out.
- `refactor_tool(mode="dead_code")` accounts for every function and class in
  scope: it also lists the ones it leaves out though nothing names them
  (`unnamed`), such as properties, validators, and event handlers.
- Grammar pins move to upstream's latest: tree-sitter-c-sharp 0.25.1
  (5d0a9d9), tree-sitter-php 0.26.0 (5c10d02), tree-sitter-kotlin d6af96d,
  tree-sitter-scala f1a92e8, tree-sitter-dart 0038280, tree-sitter-c
  d15369a, tree-sitter-cpp 70095df, tree-sitter-elixir 8361af6,
  tree-sitter-gdscript 872e2e9, and tree-sitter-perl 5298c16 (from its
  `release` branch, 20ba118, which carries the generated sources). Their
  extractor versions move, so the next update re-parses those languages.
- C# no longer carries a local grammar patch: tree-sitter-c-sharp 0.25.1
  parses `#if` around a binary operand and around initializer elements on
  its own.
- `review_tool(mode="changes")` answers faster on a change of many files: it
  reads the files' base versions through one git process instead of one or two
  per file, parses them in parallel, and lists the graph's files once.
- `refactor_tool` answers faster: `mode="dead_code"` reads the names of
  called receivers once instead of scanning every edge per class, and
  `mode="suggest"` looks for unused symbols once instead of twice and reads
  the history of its hotspot candidates in parallel.
- `dagayn update` after a one-file edit takes about 20% less time on this
  repository and 35% less on a larger one: call resolution looks again only
  at the calls its last pass may have changed, the search index is counted
  without reading its text, opening a graph no longer scans every edge, and
  builds and updates cache up to 256 MB of the graph instead of 64 MB.

### Fixed

- `untested_change` gives a function the same verdict every time. When a
  module or a caller was reached both by a plain reference and by a call that
  importing or using it runs, the walk kept whichever it met first and could
  miss the tests behind the other.
- Python: an absolute import resolves to a package in a src layout
  (`import pkg` in `tests/` to `src/pkg/`). It was left unresolved, so the
  graph had no import, call, or test edge from the tests of such a project
  to its code. The next update re-parses Python files.
- `refactor_tool(mode="rename")` edits a name on its own line of a bracketed
  import (`from x import (` ..., `import {` ... `} from`), and an
  import from a file that only passes the name on. It left both as they were,
  so applying the rename broke the import.
- Applying a rename keeps the name of a module called like the symbol:
  `from shared import shared` and `shared.shared()` became
  `from renamed import renamed` and `renamed.renamed()`.
- A rename no longer lists a call through an alias, whose line does not have
  the name.
- C++: `using namespace std;` still marks bare calls (`sort(...)`) as
  likely standard library calls under tree-sitter-cpp 70095df, which names
  the namespace a `namespace_identifier`.

## 12.0.0 — 2026-12-25

### Changed

- **Breaking:** over MCP, `query_graph_tool` and `semantic_search_nodes_tool`
  answer in text instead of JSON: rows grouped by file, each with the source
  line that backs it (the call or import, or the declaration), and nothing
  the rows already say. The reply for 40 callers goes from 13,464 characters
  to 5,925 with every row kept, and `minimal` no longer cuts rows that
  fit as text. In a prototype measured with Opus 5.6 the same answers cost
  37% less ([results](eval/reply_levels/RESULTS.md)). These replies carry no
  `structuredContent`, and the two tools no longer advertise an output
  schema. `detail_level="verbose"` and `dagayn tool` still return the JSON.
- **Breaking:** over MCP, `review_tool` and `ensure_graph_tool` answer in text
  too, without `structuredContent` or an output schema. A review lists broken
  references and unedited callers first, each with its source line, then the
  functions no test reaches by file, then each test command once. A ready
  graph is one line. Replies recorded from real sessions are 85% and 94%
  shorter in this form. `review_tool(detail_level="verbose")` and
  `dagayn tool` still return the JSON; `ensure_graph_tool` has no JSON over
  MCP any more, except for an error.
- Local embedding sends eight texts per request instead of one, about 1.7
  times as fast with a current llama.cpp. Pass
  `--local-embedding-batch-size 1` for the old behavior
  ([measurement](docs/LOCAL-EMBEDDINGS.md#build-and-update)).

### Fixed

- Moving a file to another path of the same module (`util.rs` to
  `util/mod.rs`, `lib.py` to `lib/__init__.py`, `util.ts` to
  `util/index.ts`) no longer leaves its importers pointing at the old path
  after `dagayn update`. `review_tool` reported those imports as dangling.
- An embedding server that answers with `null` or `NaN` in place of numbers,
  as llama-server does with a corrupt model file, is reported as such, with
  what to do.
  Search said only `must be real number, not NoneType`, and `dagayn` took the
  server for a working one.

## 11.3.0 — 2026-12-24

### Added

- `flow_tool(mode="path", symbols=[...])` returns the shortest call chains
  among 2 to 8 symbols, in whichever direction they call. Where static
  calls do not connect them, `possible_links` names the unbound calls,
  overrides, and stored or passed functions between what one reaches and
  what reaches the other. These are leads; the graph gains no edge
  ([Paths between symbols](docs/plans/FLOW-TOOL-TARGET.md#paths-between-symbols)).
- `dagayn build --scip` works for Go without installing scip-go. When a
  repository has a `go.mod`, `go` is on `PATH`, and `scip-go` is not, the
  build downloads the pinned release (0.2.10) once from GitHub, checks its
  SHA-256, and keeps it in the user's cache directory. An installed scip-go
  or `DAGAYN_SCIP_GO` is used instead when there is one
  ([SCIP call resolution](docs/COMMANDS.md#scip-call-resolution)).

### Changed

- `dagayn update` and `dagayn build` do less work for the same graph. On
  this repository an update after a one-file edit runs 51% fewer
  instructions and peaks at about 165 MB instead of 300 MB, and a full
  build runs 31% fewer. Post-processing no longer parses every call's
  metadata once per pass, a full build writes the search index once instead
  of twice, and community detection reads only edge endpoints.
- tsrs, the TypeScript checker behind `dagayn-scip-typescript`, moves from
  `e906c9e4` to `48f84ed6`, which follows the 7.1.0 release. It needs Rust
  1.100, so the workspace now targets 1.100.0.
- ruff and ty, behind the Python extractor and `dagayn-scip-python`, move
  from `e139fbd6` to `c43b2afd`.
- Rust dependencies: pyo3 0.30, rusqlite 0.43 (bundled SQLite from
  libsqlite3-sys 0.40), sha2 0.11, toml 1, and the rest of `Cargo.lock`
  refreshed within its semver ranges.
- Python dependencies: `uv.lock` refreshed (fastmcp 4.2.1, mcp 2.3.0,
  ruff 0.17.5, pyrefly 1.4.1), and the `dev` extra allows pytest 9.
  fastmcp 4.2 advertises `listChanged: true` for prompts and resources
  in `initialize`; the MCP snapshots and `mcp_surface.json` follow.
  `server/discover` is unchanged.
- CI uses `actions/checkout@v7` and `astral-sh/setup-uv@v10.3.3`.
- The `ensure_graph_tool` reply names at most 10 files per list and counts
  the rest (`changed_files_omitted`, `dependent_files_omitted`,
  `change_file_sources_omitted`). A pull of 551 files used to answer with
  112 KB of file names.

### Fixed

- Community names keep every letter of a camelCase name. `getUser` was
  split as `geUser`, so names were built from words like `geuser`. The next
  full build renames the affected communities.
- An update gives the same communities each time. The edges of the region
  it clusters again came in hash order, so the same edit could split them
  differently, and edges between communities were dropped when the region
  had more than 450.
- `build --scip` settles Go calls from scip-go 0.2.10. That version writes
  positions only in SCIP's typed ranges, which the overlay did not read, so
  every call stayed unmatched.
- `refactor_tool(mode="rename")` no longer edits calls of another symbol
  with the same name. A call bound to another definition was listed as a
  `medium` `bare_call` edit, and `apply_refactor_tool` applied it.
- `refactor_tool(mode="rename")` takes a `qualified_name` (or `Type.method`)
  as `old_name`. It used to fall back to the first search hit, often the
  file itself, and every edit of the preview was skipped. A bare name is
  looked up exactly, not among the first ten search hits, and a name no
  symbol has is `not_found` instead of a preview of the closest hit.
- The `ensure_graph_tool` description, the `trust` section, and the skills
  say what a plain call does: it indexes uncommitted edits, so `force=True`
  is not needed for them. The `trust` section no longer names
  `missing_flows`, which nothing reports since 10.0.0.
- The installed Markdown policy gives the slug rule the parser uses: each
  space or hyphen becomes a `-`, with no collapsing.
- `nix develop` starts again: `flake.lock` pinned a rust-overlay older than
  Rust 1.100.0.

## 11.2.0 — 2026-11-09

### Added

- CI gates Go test reach (#293). The `rust-backend` job runs testify
  v1.12.1's tests with coverage (`eval/go_test_reach_corpus.sh`), builds
  its graph, and fails when untested precision, recall, or tested
  precision falls below `eval/test_reach_go_thresholds.yaml`: 0.93, 0.96,
  and 0.96, against 0.965, 0.993, and 0.991 measured at go extractor 20.
- CI gates TypeScript test reach the same way, on cfwdon's web-ui
  (`eval/ts_test_reach_corpus.sh`, `eval/test_reach_ts_thresholds.yaml`):
  floors 0.81, 0.43, and 0.73, against 0.842, 0.468, and 0.765. Tested
  precision is under the 0.90 bar, so this floor only stops regressions
  (#295 tracks the gap).
- Python 3.15 is supported: CI runs the tests on it and the prebuilt
  wheel is checked on it. The `watchdog` requirement is now
  `>=4.0.0,<8`, since only watchdog 7 has 3.15 wheels.

### Changed

- The prebuilt wheels use the stable ABI (`cp312-abi3`): one wheel per
  platform (Linux x86_64, macOS arm64) serves CPython 3.12 and later,
  instead of one wheel for each Python version (#341). A release now
  uploads 2 wheels of about 51 MB instead of 6, which keeps the PyPI
  project under its 10 GiB limit for longer. The 11.1.0 upload hit that
  limit.

### Fixed

- Rust test reach no longer calls nine tested functions untested on
  dagayn itself. The graph now follows three rules the language sets.
  A bare call of a name a `use` brought in (`use crate::query::f; f()`)
  reaches the function through the module's own re-export
  (`pub(crate) use rows::f`), even when another `f` is visible. A
  closure bound by `let f = |..| f(..)` calls the `f` that was in scope
  before the `let`, not itself. A function in a tuple, an array, or a
  struct field's value (`Some((is_builtin, "k"))`) is a reference. A
  struct pattern's shorthand field (`let S { ranges } = s`) is now a
  local, so it no longer counts as a reference to a same-named function.
  Rust extractor 28 -> 29. On dagayn the Rust gate goes from untested
  precision 0.437, recall 0.282, tested precision 0.952 (135 untested
  claims) to 0.464, 0.278, and 0.952 (125 claims).

### Removed

- The Python embedding search is gone: the numpy matmul path and the
  pure-Python cosine loop. Semantic search always uses the Rust native
  search, as the default `rust` backend did, and native errors reach the
  caller. `DAGAYN_EMBEDDING_SEARCH_BACKEND` is no longer read, so `auto`
  and `python` have no effect. The `numpy` extra is removed, and
  `dagayn[all]` and `dagayn[dev]` no longer install numpy.
  `tools/embedding_search_benchmark.py` now times only the native search;
  its `--compare-numpy` and `--compare-python` options are removed.
- The Python wrappers over analyses that Rust already answers are gone:
  `dagayn.architecture` (the networkx dependency-graph projection and its
  `find_adp_violations`), `dagayn.flows`, `dagayn.entry_point_heuristics`,
  `dagayn._scope`, `dagayn.contracts.dependency_profiles`, and the
  `dagayn.refactor` package. `architecture_analysis_tool`, `flow_tool`, and
  `refactor_tool` return the same answers as before, because Rust computed
  them already. The `networkx` requirement is dropped, and with it the
  `types-networkx` type stubs and their `numpy` dependency. Code that
  imported those modules must call the Rust tools or the `GraphStore` JSON
  methods instead.

## 11.1.0 — 2026-11-07

### Added

- G8, the pre-registered rerun of the Go agent experiment
  (`eval/g8_go/PREREG.md`). Its primary test is eight new questions in
  G7's four kinds on testify v1.12.1 and compress v1.20.1. They were drawn
  by a seeded rule from candidate pools built with scip-go v0.2.7 and
  per-test Go coverage before dagayn answered them. G7's eight questions
  were rerun as a report-only comparison. The bar is G7's (0.85x tokens or
  time at Holm p < 0.05, at equal exact matches). The first-class
  languages plan records the owner's decisions of 2026-11-04: Go
  first-class is 11.1.0's goal, and G8 decides it.
- G8's results (`eval/g8_go/RESULTS.md`): the bar is not met. On 11.0.0,
  agents with dagayn used 1.20x the tokens of agents without it (Holm p =
  0.0003) and 0.97x the time. They gave 73 exact answers out of 80,
  against 79 without dagayn. In 34 of the 160 dagayn runs, the first call
  named the method as `(*T).M`, or as a `T.M` that names one node, and
  got `not_found` or a false `ambiguous` (#275). Go stays short of first-class.
- G9, the pre-registered Go agent experiment under the owner's revised bar
  (`eval/g9_go/PREREG.md`). After G8, the owner redefined
  Go's bar: 0.85x tokens or time (Holm p < 0.05) is tested only on LONG
  questions, the kinds where the baseline needs many steps, and SHORT
  questions must keep the token ratio at most 1.10 with no fewer exact
  answers. LONG is test reach, or a callers question whose target's name
  is called on at least 200 lines, a rule fixed from G7's and G8's
  baseline turn counts before the draw. Twelve new questions (8 LONG, 4
  SHORT) were drawn by a seeded rule on testify, compress, and kong
  v1.15.0, the added third repository, before dagayn answered them. The
  first-class languages plan records the decision and two exploratory
  pilots of the fixes since G8.
- G9's results (`eval/g9_go/RESULTS.md`): the bar is not met. On the 8
  LONG questions, agents with dagayn took 0.79x the time of agents without
  it (Holm p = 0.0003) at 0.95x the tokens, with 77 exact answers out of
  80 against 75, so the LONG part holds. On the 4 SHORT questions they
  used 1.17x the tokens, above the 1.10 guard, with 40 exact against 37.
  The SHORT cost came from kong (K3 1.66x, K4 1.37x). The dagayn arm made
  one model request more than the baseline there, and 36 of 40 runs
  searched for the name after a complete answer. Go stays short of
  first-class.
- G10, the pre-registered Go agent experiment on new questions and an
  untuned repository (`eval/g10_go/PREREG.md`, #323), and its results
  (`eval/g10_go/RESULTS.md`): the bar is not met. Twelve new questions (8
  LONG, 4 SHORT) were drawn by a seeded rule on testify, compress, kong,
  and chi v5.5.0, the added repository that no fix since G7 was tuned on,
  which carries six of them. The candidate reached dagayn through the CLI
  (`dagayn tool` in the shell, no MCP server), on go extractor 18. On
  LONG, agents with dagayn used 1.03x the tokens and 0.98x the time of
  agents without it (Holm p = 1.0), with 75 exact answers out of 80
  against 76. On SHORT they used 0.92x the tokens, within the 1.25 guard,
  but gave 39 exact answers against 40. The one miss kept a row that
  dagayn listed from chi's `_examples/` directory. No run called
  `ToolSearch`. Go stays short of first-class.

### Changed

- `dagayn tool` prints its JSON on one line without indentation, so an
  agent that calls dagayn through the shell reads fewer tokens. Pipe it to
  `jq` to read it. `--format summary` is unchanged.

- `query_graph_tool` answers an ambiguous target for each candidate when
  at most five nodes carry the name exactly, or as a respelling such as
  `(*T).M` (#307). The reply stays
  `status="ambiguous"` with `result_count: 0`, `results: []`, and
  `candidates`, and adds `answers`: per candidate its `target` (the
  qualified name), `result_count`, `results_complete`, and at most 20
  rows, the `detail_level="minimal"` rows a direct query on that
  qualified name gives, in its order. `next` holds the full query for
  each answer that was cut, and is empty when none was. In G9, 12 first
  calls with a bare or half-qualified method name (`IsBool`,
  `(*Assertions).True`) cost one more request to resend; kong's `IsBool`
  now gets the five answers in 3.6K characters. `source_of`, names
  with more than five matches, and search hits that only look like the
  name keep the list and the retries.
- For a Go target, `query_graph_tool` lists rows where the Go tools
  building the target's module do not look apart from the answer (#325):
  a directory or file whose name starts with `_` or `.`, a `testdata`
  directory, or a directory under another `go.mod`. The rows of
  `callers_of` (every `depth`), `callees_of`, `importers_of`, and
  `tests_for` there move from `results` to `outside_module` (compact rows
  with a `reason`, at most 10 at `minimal` and 20 at `standard`) with
  `outside_module_count`. They are not in `result_count` or `next`, and
  the summary says how many and where. The account of unbound calls
  leaves them out too, so it no longer names `_examples/` functions to
  read first. `tests_for`'s `test_reach`, and with it `review_tool`'s
  `untested_change`, no longer counts a test or caller there: `go test
  ./...` does not run it. In G10, `callers_of` on chi's `Mux.Get` listed
  13 `_examples/` functions among 89 rows and named one to read first;
  it now answers 76 rows with those 13 in `outside_module`. Go extractor
  19: the File node records `go_module_dir`, the directory of its
  `go.mod`, so Go graphs re-parse on the next update. Other languages are
  unchanged.
- The ambiguous summary names the spelling to resend: a candidate's
  `qualified_name`, or `path::Type.Method` (for Go also
  `path::(*Type).Method`).

### Fixed

- A Go `callers_of` summary lists the calls that go to no definition by
  package, file, and line. Before, their order within the target's package
  followed the order the files were parsed in, so the same graph could
  name one call's line before or after another's from one build to the
  next (CI on Linux saw the other order from macOS).
- Go `callers_of` no longer says callers may be missing because of calls
  on a concrete standard-library type (#329). A method call on a value
  the code writes through a pointer (`t *testing.T`, `new(T)`, `x.(*T)`)
  or as a composite literal (`&bytes.Buffer{}`) is that type's own
  method: a pointer to an interface has no methods, and no composite
  literal is of an interface type. Such calls are counted apart ("the 41
  that go to no definition are on concrete library types (testing.T and
  testing.B), which cannot reach Context.Run"), are not named to read,
  and do not send `next` there. When no other call is unbound, the
  summary says no direct caller is missing. A call on a library value
  written bare (`w io.Writer`, `var buf bytes.Buffer`) may be through an
  interface and keeps today's account. In G10's K6, `callers_of` on
  kong's `Context.Run` listed all 10 callers and still named 22
  functions to read, and every run searched again. Go extractor 20: the
  call records `receiver_concrete`, so Go graphs re-parse on the next
  update. Other languages are unchanged.
- `tests_for` without rows lists the tests that reach the target through
  its callers, and its `next` returns them (#326). In G10's H2,
  `tests_for(prettyStack.parse)` on chi named `TestRecoverer` (4 hops)
  and sent the agent to `callers_of` with depth 6, which returned 4
  functions and no test, and said "No caller the graph records is
  missing": the tests pass `Recoverer` as a value (`r.Use(Recoverer)`),
  which that walk did not follow. The reply now carries
  `test_reach.through_callers`, as a reply with rows does (#327), and each
  listed test has `value_use` (`user`, `value`) when its path passes a
  value use, which the walk counts as a call. The summary names the first
  three ("TestRecoverer (4 hop(s), uses middleware/recoverer.go::Recoverer
  as a value)") and says that a stored value may never be called. `next`
  starts with `tests_for` on the caller the nearest tests go through
  (`tests_for(Recoverer)`, which lists all three), not `callers_of`.
  Where no test is reached, the summary says so and `next` keeps
  `callers_of` with depth 6, to read the callers.
- Go `callers_of` with a depth lists, at every hop, the places that use a
  caller as a value (relation `references`), as its first hop already
  did, and does not walk past them (#326). On chi,
  `callers_of(prettyStack.parse, depth=6)` now lists `TestRecoverer`,
  `TestRecovererNoColor`, and `TestRecovererAbortHandler` at hop 4, and
  its summary says "3 use it or a caller as a value ...; the walk does
  not go past them" instead of "No caller the graph records is missing".
- The nearest test prefers a test function to a Go example, benchmark,
  or fuzz target at the same hop, and to a helper in a test file (#326).
  In G10's C13 the nearest test of `Index.LoadStream` was
  `ExampleIndexStream`; it is now `TestSeeking`. Tests at the same hop
  and of the same kind still tie by name (#318).
  `test_reach.through_callers` lists them in the same order.
- A `depth` above 6 says that the walk went 6 hops (#326): the reply has
  `depth_requested` and its summary says "depth 10 is above the maximum,
  6, so the walk went 6 hops". Before, `depth=10` was answered "within 6
  hops" with no note.
- `tests_for` with rows says which tests reach the target through its
  callers (#327). In G10's H1, `tests_for(ThrottleWithOpts)` on chi gave
  its 2 direct tests with `results_complete: true` and said nothing of
  the 4 that run it through `ThrottleBacklog`. A reply with rows now adds
  `test_reach.through_callers` (`count`, `hop_limit`, `truncated`, and the
  first 10 tests with `hops` and `via`, the caller they reach it through)
  and a summary sentence: "The rows are the tests linked to it directly;
  5 more test(s) reach it through its callers within 4 hop(s) and are not
  rows ...", naming the nearest three. `next` starts with `tests_for` on
  the callers they go through. `results_complete` still describes the
  rows. The tests come from the walk behind `test_reach.nearest_test`,
  collected within the language's hop limit (6 for Rust, which has none)
  and stopped at 500 nodes (`truncated`). Only test functions are listed,
  not helpers in test files. Replies without rows, and the nearest test,
  are unchanged. An ambiguous reply's answer counts them in
  `tests_through_callers_count`.
- `tests_for` lists the tests that use a function as a value (#328). In
  G10's H2, `tests_for(Recoverer)` on chi gave only `TestRecoverer`, by
  its name, with `results_complete: true`; `TestRecovererNoColor` and
  `TestRecovererAbortHandler` pass `Recoverer` the same way
  (`r.Use(Recoverer)`). A test with a value reference to a function, the
  edge the nearest-test walk already follows, is now a row with
  `coverage_source: "value_use"` and evidence "test uses target as a
  value"; on chi all three are rows. A reply whose every row is chosen by
  name (`coverage_source: "heuristic"`) now has `results_complete: false`
  and says so in its summary. In an ambiguous reply, such an answer is not
  counted as cut.
- `query_graph_tool`'s `candidates_truncated` is true only when the name
  matched more nodes than `candidates` lists. It was true whenever five
  were listed, so kong's `IsBool`, which names exactly five methods, said
  there were more.

- `tests_for` names the same `test_reach.nearest_test` on every call. When
  several tests sat at the same hop count, the walk returned whichever it
  met first, and its order followed a hash map: one compress function got
  four different answers in 12 runs (#315). The first test by qualified
  name now wins. A tie that was stable before can name a different test
  once, because the old pick followed file order, not name order.
- A Go `callers_of` summary no longer says callers may be missing when
  the graph knows they are not, and says what each call of the name that
  goes to no definition is. In G9, 36 of 40 SHORT-question runs grepped
  the name after a reply with `results_complete: true`, quoting a summary
  that said callers may be missing (`eval/g9_go/RESULTS.md`). The rules,
  all from graph facts:
  - When every such call lies in a function the reply already lists, the
    summary says no caller is missing from the list, says that bare-name
    rows are matched by name, and names no function to read. On compress,
    `zstd/enc_base.go::fastBase.CRC` (G9's C12) said "8 calls named CRC go
    to no definition ..., so callers may be missing: read
    zstd/encoder.go::Encoder.writeJobs, ..." about its own five rows. It
    now says "their 8 calls of CRC that go to no definition are all
    through interface encoder (zstd/encoder.go:32)".
  - Each such call is classed by its edge: through an interface the
    repository declares (its receiver's static type, with the interface's
    place), on a standard-library or dependency type (`external_symbol`),
    or on a value of unknown type (naming the function that returned it
    when the graph knows). Only calls of the last kind are left to read.
    A call through an interface or on a library type comes with when it
    can reach the method: only where the value's dynamic type is the
    method's type or embeds it. On kong, `model.go::Value.IsBool` (G9's
    K3) said "read those lines to decide"; it now says that both calls,
    at mapper.go:767 and in `Value.IsBool` itself at model.go:338, go
    through interface BoolMapper (mapper.go:131). A call on a typed value
    is a method call, so it is no longer counted for a plain function.
  - `next` no longer reads a row the reply already lists for its unbound
    calls (C12 listed `source_of` on `Encoder.writeJobs` twice). With no
    call of unknown type outside the rows, it reads the interface the
    calls go through instead.
  - A complete answer for a method adds how its calls were bound: "every
    call named Contains in the repository, _test.go files included, is
    bound to a definition, a method call by its receiver's static type".
  `results_complete` and every field keep their meaning, and the rows do
  not change.

- A Go method call on what a standard-library function returned is now
  that package's (#286). `zw := gzip.NewWriter(&buf); zw.Reset(&buf)` is an
  external call,
  `compress/gzip.NewWriter().Reset`, and so is `r, err :=
  gzip.NewReader(..); r.Reset(..)`. Go `callers_of` no longer counts these
  calls among the ones that go to no definition, and no longer names their
  functions to read. On compress v1.20.1, `gzip/gzip.go::Writer.Reset`
  (G9's C11) counted 82 such calls and named
  `gzip/example_test.go::ExampleReader_Multistream` first, with `source_of`
  on it as the first `next` call. It now counts 76 and names
  `gzip/gunzip.go::Reader.readHeader` first. A call on a value of a
  declared standard-library or dependency type (`w.Write(p)` on `w
  io.Writer`) is still counted, since that type may be an interface. A
  call on what a builtin or a generic standard-library API returned is
  still counted too (`best := slices.MaxFunc(nodes, f); best.Visit()`,
  `c := p.Load()` on `p atomic.Pointer[Node]`), since that value may be of
  the module's own type. A call on what a dependency's function returned
  is still counted as well, since the graph cannot tell whether that
  function is generic (`lo.MaxBy(nodes, f)`). Go extractor 18: graphs rebuild on the next update.
- A complete Go `callers_of` answer with at most six calls of the name
  bound to no definition now gives each call's line, grouped by the
  function it is in, and says that every other call of the name is bound:
  "the 3 that go to no definition (...) are at suite/suite.go:133, :182
  and :199 in Run: read those lines to decide whether they call SetT". The
  first `next` call reads that function and names its lines. Before, the
  summary counted the calls and named the function, and agents grepped the
  repository for the name instead of reading it (G8 pilot, T7). With more
  than six such calls the summary keeps its count-and-callers form.
- Go calls bound within a package are `HIGH`, not `MEDIUM`, so a
  `callers_of` made only of them answers with `confidence: "high"`. This
  covers a plain call of another file's function and a method call on a
  receiver typed by a parameter, a struct field, or a returned type
  (`assert := New(t); assert.JSONEq(..)`). Before, the reply said
  "medium" for 10 of the 12 G8/G7 `callers_of` questions, and agents
  re-checked the rows with a text search. Against scip-go, those
  `MEDIUM` edges were as precise as the `HIGH` ones. On testify v1.12.1
  and compress v1.20.1, all 7,363 that could be checked name the
  definition scip-go names. The 188 edges in build-tagged files that
  scip-go does not index were left out of that count. Rows are unchanged, and only the reply's `confidence` and each
  row's `confidence_tier` change. The Go extractor version is now 17, so
  the next `dagayn update` re-binds the calls of unchanged files.
- A complete `callers_of` answer on a Go function or method now says what
  it checked, instead of the caveat "calls dispatched at run time are not
  edges" (G8 defect 5). When every call of the name is bound to a
  definition, the summary says so: "every call named init in package gzip,
  _test.go files included, is bound to a definition". An unexported name
  counts the calls in its own package, and an exported name counts the
  calls in the whole repository. When some calls of the name go to no
  definition in the repository, the summary gives their count and up to
  three callers to read, from the target's package first. Such calls are
  made through an interface, on a value of unknown type, or (for an
  exported method) on a standard-library or dependency type, such as
  `w.Write(p)` on `w io.Writer`. `next` then starts with
  `source_of` on the first caller. On the G8 and G7 targets, the summaries
  of `Suite.SetT` and `Suite.T` now name `suite/suite.go::Run`, which is
  the caller missing from both lists, and the summary of `Writer.Reset`
  names `testResetOutput`. The rows are unchanged. The server
  instructions, the `trust` docs section, and the prompts' rule 4 now say
  how to read such a reply. A reply with `status` ok, `results_complete`
  true, and a summary that says nothing is missing is the full answer for
  what that summary covers, so do not count it again with grep.
- `callers_of` on a Go function used as a value now lists the place that
  uses it, with `relation: "references"`, and its summary says that callers
  through the value may be missing (#235, G8 C7). Before, `callers_of` on
  compress's `gzkp.NewWriter` listed only its test and said no direct caller
  was missing, though `NewWrapper` stores it in `GzipWriterFactory.New`. The
  go extractor (version 16) records a function on the right of an
  assignment, passed as an argument, returned, or in a composite literal as
  a REFERENCES edge, as 11.0.0 did for method expressions (#260). A rename
  preview of such a function now edits that place too. Calls through the
  value are still no edges. A name the function declares (a type switch
  variable, a `select` receive variable, a local `const`) is never such a
  reference, so `callers_of` and a rename of a same-named function of
  another file leave it alone.
- `review_tool` no longer reports a Go bare name as a remaining reference
  to a removed function of an imported package. In Go, `Level` in package
  `p` is `p`'s own `Level`; `q.Level` is spelled through the package. A
  bare name still counts in a file that dot-imports the package
  (`import . "example.com/demo/q"`), which the go extractor now records as
  `dot_import` on the import edge.
- `query_graph_tool` and `flow_tool` resolve a method named the way its
  language writes it (#275). A Go target `(*T).M`, `(T).M`, or `*T.M`,
  with or without a `path::` prefix, resolves as `T.M`, and a Rust
  `Type::method` as `Type.method`. A `T.M` that names one node resolves to
  it in any language; before, the target matched no node's name and the
  reply was `ambiguous` with the name search's other hits, such as the
  method's callers. A `T.M` that several types define is still
  `ambiguous`, and its candidates are now only those methods. Replaying
  the first dagayn call of G8's 157 recorded runs on the G8 graphs, 34 of
  the 47 that got `not_found` or `ambiguous` now resolve to the node the
  question names.
- A `query_graph_tool` list that the output budget cuts now names the call
  for the rest (G8 defect 4). At `standard` and `full`, `next` starts with
  the same call and a new `offset` argument set to the rows shown so far,
  and following it reaches the last row. At `minimal` it starts with the
  `standard` call, as before. Before, a cut `standard` list offered
  only `source_of` calls: G7's T1 showed 63 of 505 rows and no way to get
  the other 442. A walk stopped at its 500-row limit now says that no page
  lists the nodes past it. `tests_for` with no direct test no longer says
  "no test in it reaches it" for a node that has callers. On G8's T5 it
  said that while its own `test_reach` named a test one caller away, and
  its `next` was empty. Its `next` now starts with `callers_of` at depth 6.
  The reply fields are unchanged. `_truncation.results` gains `offset` on
  a page after the first.
- `tests_for` on a Rust method no longer lists a test double's method of
  the same name from a crate's `tests/` directory (#262). A function there
  was a `Test` node by its path, so `Repo.new` in
  `crates/dagayn-tools/tests/tools.rs` was a candidate test for
  `Args.new`. Under `tests/` or `test/`, as elsewhere, only a test
  attribute (`#[test]`, `#[tokio::test]`, `#[rstest]`, ...) now makes a
  `Test` node; the helpers and doubles there are Functions marked
  `is_test`, which `tests_for` takes only by a test-like name (#258). The
  functions of a `#[cfg(test)]` module file stay `Test` nodes. Rust
  extractor 28. On dagayn, 72 functions under `tests/` move from `Test` to
  Function (Rust `Test` nodes 915 to 845 with this change's own tests),
  and `tests_for` on the 54 production functions that share a name with
  one drops 4 same-name rows (`Args.new`, `NotebookCell.new`,
  `PySource.new`, `answer`). Test reach does not move: it counts `is_test`
  nodes, so Rust stays at untested precision 0.442, recall 0.27, tested
  precision 0.949 (3,162 functions to 3,161), and Python at 0.934, 0.656,
  0.949 on 1,134.
- A queued task that runs past its budget is no longer left `running` (#265).
  The watchdog now records the overrun as a failed attempt before it stops
  the worker. The task is retried up to 3 times and then parked `dead`, and
  edits made meanwhile coalesce into the retry instead of each queuing a new
  `update`. Once an `update` is parked `dead` for overruns, the worker skips
  hook updates until the graph changes some other way, such as a manual
  `dagayn update` or a session prepare, so the budget is not spent again on
  every edit. A dead `update` (or one a crashed worker left `running` past its
  budget) that the graph has not caught up with since is now reported.
  `dagayn status` prints a `Hook updates: stopped` line naming the task, and
  MCP replies carry a new `hook_updates_stopped` missingness code (severity
  medium, also in `graph_health.reason_codes`). Both say to run
  `dagayn update` or create `.dagayn/hook-skip`.
- `dead_code` no longer counts two kinds of non-use as uses in its source
  scan. First, a definition's own doc comment, the comment lines directly
  above it (read through attribute lines, stopping at a blank line), no
  longer keeps it alive (#244). A Go doc comment starts with the name it
  documents, so an unused documented Go function was never reported. On
  compress v1.20.1, 13 unused functions are now reported, among them
  `dict/builder.go::hash3` and `gzhttp/compress.go::acceptsGzip`. kong,
  testify, scip-go, and dagayn itself report the same symbols as before.
  Second, in a JavaScript, TypeScript, or Python file, a mention of a name
  that the file imports from another module no longer keeps a same-named
  definition alive (#257). This covers the import line and the calls and
  references the graph resolved through that import. An application's
  unused `format` is now reported when another file imports `format` from
  `date-fns` and calls it, and a Python `dedent` when another module
  imports `dedent` from `textwrap`. Other mentions in that file, such as a
  string or a member access, still count, and so does a same-named
  definition in another file. Not covered yet: an import split over
  several lines, where only the statement's first line is matched.

## 11.0.0 — 2026-11-04

dagayn is a tool for agents, so the surfaces built for a human to look at,
and the tools whose answer another tool already gives, are gone (see
Removed).

### Added

- A Cloudflare Worker test's request counts as calls (T3 of the
  first-class languages plan). A caller of `SELF.fetch` from
  `cloudflare:test` calls the worker's `default.fetch`, or the entry module
  itself when its default export is a Hono app (`export default app`). The
  worker comes from the `main` of the nearest `wrangler.toml` /
  `wrangler.json` / `wrangler.jsonc` (a new `worker_entry` manifest bridge;
  a change to one re-runs post-processing in an incremental update). A Hono
  app (`new Hono()` at module scope, or a chain on it such as
  `.basePath("/api")`) stands for the file that registers its routes:
  `app.route(prefix, sub)`, `app.fetch(..)`, and `app.request(..)` call
  that file, whether the app is imported or declared in the caller's own
  module (a Worker whose default export also has `scheduled`). The
  `app.fetch` call was previously bound to an unrelated `fetch` method.
  The pass restores that edge and its own TESTED_BY edges on every run, so
  a graph is the same after one post-processing run or several; an edge
  whose original target has been deleted goes back to the bare member
  name. A hook update that touches only a manifest re-runs
  post-processing but still skips local embedding. On tstodon, the functions that ran but are called untested fall
  from 482 to 10, and tested precision falls from 0.996 to 0.964, because a
  request reaches every route. web-ui does not change
  (docs/plans/TYPESCRIPT-SUPPORT-MEASUREMENTS.md#t3-request-boundary-edges).
  Not matched yet: `export default { fetch: app.fetch }` (no
  `default.fetch` node), `export default new Hono()...`, and a sub-app
  imported by default and mounted under another local name. The javascript
  extractor is now version 15: a File records its Hono apps (`hono_apps`),
  and a member call on an imported repository value records the value and
  the member (`receiver_import`), or on an app of its own module
  (`receiver_app`).
  `strip_jsonc_comments` keeps non-ASCII text and leaves commas inside
  strings alone.
- The test-reach eval (`eval/run_test_reach_eval.py`) reads an istanbul
  `coverage-final.json`, which vitest's `json` reporter writes from either
  coverage provider, as TypeScript and JavaScript coverage (M1 of the
  first-class languages plan). On tstodon 538 of the 978 functions that ran
  are called untested (untested precision 0.091, recall 0.964, tested
  precision 0.995), 470 of them under Hono route handlers that tests reach
  only through `SELF.fetch`; on cfwdon's web-ui tested precision is 0.765,
  mostly calls inside event handlers the tests never fire
  (docs/plans/TYPESCRIPT-SUPPORT-MEASUREMENTS.md). No floor is set.
- G7, the pre-registered Go agent experiment of the first-class languages
  plan (`eval/g7_go/`): eight questions in M3's four kinds on testify
  v1.12.1 and compress v1.20.1, with answer keys from scip-go v0.2.7 and
  per-test Go coverage, each entry read against the source. Over 160 runs
  (Claude Haiku 5.5), agents with dagayn used 1.00x the tokens (Holm p =
  1.0) and 0.91x the time (Holm p = 0.21) of agents without it, at 78
  against 74 of 80 exact. The bar (0.85x tokens or time) is not met, so Go
  is not first-class (eval/g7_go/RESULTS.md). `run_agent_tokens_eval.py`
  reads Go spellings of a method (`(*T).M`, `*T.M`, `T[K].M`) and a subtest
  suffix as the same symbol.
- M3, the pre-registered Python agent experiment of the first-class
  languages plan (`eval/m3_python/`): eight questions a short script cannot
  answer (test reach, callers on an unnamed receiver type, callers through
  a table, what a change left unedited), on dagayn and httpx 0.28.1, with
  answer keys built from coverage contexts, a runtime call trace, and a
  hand-read sweep of every call site. Over 160 runs (Claude Haiku 5.5),
  agents with dagayn used 1.05x the tokens of agents without it (Holm p =
  0.56) at 80 of 80 exact in both arms, so the bar (0.85x) is not met and
  Python is maintained, not invested in (eval/m3_python/RESULTS.md).
  `eval/run_agent_tokens_eval.py` gains a change commit on top of the
  archived target (`change` in the tasks file), the `symbols` answer kind,
  `--build-args`, `--serve-args`, and `--keep-home`, records graph metadata
  before and after each run, and no longer fails to find `claude` when it
  shares a directory with `dagayn`.
- The test-reach eval (`eval/run_test_reach_eval.py`) reads a
  `go tool cover -func` listing as Go coverage, and `--repo` points it at
  another repository's graph. On testify v1.12.1 it reproduces the
  first-class plan's baseline: 720 of 735 functions called untested, 277 of
  the 292 that ran among them (docs/plans/GO-SUPPORT-MEASUREMENTS.md). No
  floor is set for Go.
- Go tests are tests in the graph (go extractor 9). Every node of a
  `_test.go` file has `is_test`, in the package and in its external test
  package (`package name_test`), and its top-level `TestX`, `BenchmarkX`,
  `FuzzX`, and `ExampleX` functions are `Test` nodes whose calls give
  `TESTED_BY` edges (docs/SCHEMA.md). testify v1.12.1 gets 479 `Test` nodes
  and compress v1.20.1 805, where both had none. Alone it leaves Go test
  reach where it was (277 of testify's 292 functions that ran are still
  called untested): a test calls code of another file, and those calls stay
  unresolved until the package is a namespace (the next entry).
- A Go package is a namespace (go extractor 10): each file declares its
  package's import path (`_test` for an external test package, none for a
  `//go:build ignore` file), so a plain call binds to a top-level function
  or type of another file of the package. A call through a package
  qualifier or a value of the package (`huff0.Compress()`, `cfg.Load()`)
  records `receiver` (an import's also `import_path`) and is never bound by
  name; it had bound to a same-named function of the caller's file, so
  each of testify's `require.Equal` (`assert.Equal(t, ...)`) called itself
  (304 such edges in `require`). A call on a value of unknown type is not
  bound by name either, as in Rust, and a plain call of a parameter
  (`f()`) records `callee_local`. Three Go rules of the existing
  return-type pass were too wide once these calls resolved, and are scoped:
  a typed method is looked up in its type's directory (another package's
  `Scratch` no longer makes `Scratch.prepare` ambiguous), a qualified
  return type (`io.ReadCloser`) is the imported package's rather than the
  repository's only `ReadCloser` (11 `zip.ReadCloser.Close` edges from
  `flate`, `lzw`, and `zlib` tests), and an unqualified one is a type of
  the function's own directory. `callers_of`'s name fallback counts a call
  through an import as a caller only of a function of that package. On
  compress v1.20.1, unresolved plain calls to a function of the caller's
  directory fall from 3,058 to 166, and none of the 3,665 newly bound edges
  leaves the caller's directory; on testify, functions that ran but are
  called untested fall from 277 to 42 (tested precision 0.992). The plan's
  bar of under 0.15 production functions with no caller on compress is not
  met (0.463 to 0.312): the rest are methods on values, calls into other
  packages, and build-tag variants (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- Go receivers are typed by their declarations (go extractor 11): a struct
  field's type (`s.bw.close()`, `br := &s.br`, `e.state.jobs`), an element
  of a declared slice, array, or map (`b[i]`, `range`), a channel's values,
  `make([]T, n)`, and the methods a struct gets from the structs it embeds.
  Struct nodes record `field_types` and `embedded`, and a struct of another
  file is finished in post-processing (`receiver_field`). Another package's
  type (`d *zstd.Decoder`) is bound in that package (`receiver_package`)
  instead of as the caller package's type of the name, which corrects 8
  wrong edges on compress (`z.compressor.Write` in `gzip` was a self-call).
  On compress v1.20.1 production functions with no caller go from 0.312 to
  0.257, on testify v1.12.1 from 0.330 to 0.296; all 938 new edges agree
  with scip-go (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- Go imports are bound to packages (go extractor 12). An import of a
  package of the file's own module targets the package's files, one
  `IMPORTS_FROM` edge each (`import_path`, `package_import`), without its
  tests and ignored files; an external test package (`package kong_test`)
  imports the package it tests the same way. A call through the import
  (`kong.New(...)`) binds to the package's one top-level function or type of
  the name, never to one of its test files. `importers_of` takes a
  directory (`internal/symbols`) and reports its files' importers. All 211
  in-module imports of kong, testify, scip-go, and compress now reach files
  (0 before), and functions that ran but are called untested go from 32 to
  21 on testify v1.12.1 and from 274 to 237 on compress v1.20.1
  (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- Go packages are units of the architecture map. A directory with a `.go`
  file other than a test, under a `go.mod`, is a `go_package` named by its
  import path, in place of one `go_module` per module; `unit_edges` between
  packages come from G3's package imports, and an import of a package of
  another module of the repository counts, `declared: true`, when the
  importing module's `go.mod` requires that module. On scip-go v0.2.7 the
  overview goes from 1 unit and 0 edges to 15 packages and 33 dependency
  pairs, which match the source's 32 import pairs plus one call; compress
  v1.20.1 gets 36 units, 41 pairs, and one `unstable_dependency` (`zstd` on
  `huff0`). `import_cycles` with `scope_kind="package"` or `"directory"`
  leaves out the imports of test files, which nothing imports, so an external test package
  (`package a_test`) importing a package that imports `a` is no cycle. New
  architecture cases `neg_layered_go_packages` and
  `pos_unstable_dependency_go` (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- `dead_code` and the `unused_symbol` findings of `refactor_tool` leave out
  a Go name that another module can use: a capitalized name in a package
  other than `main`, outside any `internal` directory. They count it under
  `suppressed` as `exported_api`. An unused exported name of a `main` or
  `internal` package is still reported. Over kong v1.15.0, testify v1.12.1,
  compress v1.20.1, and scip-go v0.2.7, reports go from 3 to 1. The two
  removed reports are `RoundTrip` methods behind `http.RoundTripper`. The
  one kept is `FormatCode` in scip-go's `internal/symbols`, which nothing
  calls. Benchmark, fuzz, and example functions have not been reported
  since Go tests became `Test` nodes. New refactor cases
  `pos_unused_go_function`, `pos_unused_go_internal_export`, and
  `neg_exported_go_function` (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- Terraform module inputs bridge to the code they name (#205). A module
  call records its local source directory and its inputs, and a `locals`
  entry records its value. Post-processing follows a literal from a module
  input to the module's `var.<input>`, through the values taking it
  (locals, nested module calls), to a sink: `filename`, `source_dir`,
  `handler`, `entry_point`, or a `data "external"` `program` / `query`,
  which is how terraform-aws-modules' Lambda module hands `source_path` to
  `package.py`. A handler is looked up in the code the same block names,
  and a Java `package.Class` handler matches the class. A local module
  source is an IMPORTS_FROM edge to the module's Terraform files. On the
  real-repository eval, precision goes from 3/12 = 0.25 to 77/78 = 0.987,
  recall over every literal reference from 3/97 = 0.031 to 77/97 = 0.794,
  and 93 of 108 module sources resolve (the other 15 sit in a submodule
  that is not checked out). Terraform extractor version 3.
- A Terraform path that names a directory is a CROSS_ARTIFACT edge to each
  indexed code file under it, with the directory as `reference`. Impact
  radius and `bridges_from` reach those files, and `bridge_touched` groups
  the edges of one directory into one finding.

### Changed

- **Breaking:** `graph_health` and the verbose `answerability` no longer
  carry the unlabelled `parse` and `answerability` arrays; `counts` (verbose)
  has the same figures with labels, and the compact `graph_health` is
  `status`, `score`, and `reason_codes`. The `stale_derived_structures`
  reason code is gone: it fired whenever a non-File node had no community,
  which community detection leaves after every full build for the members
  of clusters below its minimum size, so a graph that matched HEAD read as
  stale and lost 0.15 of its score (#192). `counts.unassigned_nodes` stays.
  In the MCP snapshots, 9 `minimal_context` replies lose the two arrays and
  4 of them the code (their score rises from 0.75 or 0.85 to 0.9 or 1.0).

- `dagayn build --scip` for Go was compared edge by edge with scip-go
  v0.2.7 (G6 of the first-class languages plan). dagayn's own node edges
  agree on 7,003 of 7,017 on klauspost/compress and 287 of 287 on scip-go,
  which meets the plan's 0.95 bar. scip-go's answer now replaces the
  extractor's, as Rust's, TypeScript's, and Python's indexes do: on
  compress this moves 234 `println` calls from the builtin to the
  package's own `println`, which shadows it, and changes nothing on testify
  and scip-go. A `--scip` build already took every call the extractor
  leaves open from scip-go, including cross-file calls and observed-method
  guesses, of which scip-go shows 108 of the 606 it answers wrong. A name
  declared more than once under build tags binds to the indexing host's
  file. scip-go v0.2.7 needs Go 1.25, for which
  `GOTOOLCHAIN=go1.25.3` suffices (docs/plans/GO-SUPPORT-MEASUREMENTS.md).
- `untested_change` and `tests_for`'s `test_reach` count a test up to 8
  caller hops away for TypeScript and JavaScript, up from 4
  (`test_reach.hop_limit` is 8). On tstodon all 55 functions with a test 5
  to 8 hops away ran; the change takes its ran-and-called-untested from 538
  to 483 and tested precision from 0.995 to 0.996, and leaves cfwdon's
  web-ui unchanged (docs/plans/TYPESCRIPT-SUPPORT-MEASUREMENTS.md). Python
  and Go keep 4 hops and Rust keeps no limit.
- A TypeScript or JavaScript import of a package (one that resolves to no
  repository file and is not a tsconfig alias) carries `external: true`
  and `external_package`, and the `HIGH` tier, as the calls through it
  already did (T1 of the first-class languages plan). The target keeps the
  specifier as written (`hono/cors`, with `external_package: "hono"`). On
  tstodon the imports with no mark fall from 1,026 of 3,425 (0.300) to 1,
  a missing relative module, which stays unmarked; 94 of the 1,025 are
  `cloudflare:test` and `cloudflare:workers`, which no `package.json`
  names. Other edges are unchanged. The javascript extractor
  is now version 16.
- The architecture overview's `untested_core` looks for a test as far as
  `untested_change` does for the symbol's language: 8 caller hops for
  TypeScript and JavaScript and no limit for Rust, where it walked 4 in
  every language (`caller_hops_searched` is `null` for Rust). On tstodon
  and dagayn's own graph the findings do not change. Six TypeScript eval
  cases cover the causes M1 found (T4 of the first-class languages plan):
  `pos_unused_typescript_export` (refactor), the worker request boundary,
  a shorthand member, and a call-valued constant (flow), and a helper
  reached through a request or six hops away (architecture).
- `dagayn build --scip` indexes TypeScript with an indexer dagayn ships
  (`crates/dagayn-scip-typescript`, on the tsrs checker pinned at
  `e906c9e4`, run as `python -P -m dagayn.scip_typescript` in a child
  process so a checker panic ends only the indexer) and no longer looks for
  scip-typescript or `npx`. A project without `node_modules` (in the project
  or an ancestor up to the repository root) is indexed with a hint instead
  of skipped: its own symbols resolve and only calls into packages stay
  unsettled. A reference whose symbol has several declarations (a
  function/namespace merge) is emitted once per declaration symbol, so the
  overlay counts the call `ambiguous` and leaves it rather than choosing.
  On a pnpm workspace of 26,423 TypeScript call edges the indexer settles
  21,658 (82.0%) where scip-typescript settled 21,723, 2,278 of them to the
  empty package and 545 to a workspace package of the repository (both fixed
  below), and agrees with scip-typescript on every other edge both settle;
  its root project indexes in 1.1 s where scip-typescript took 17.9 s. On a
  second corpus of 7,010 edges it settles 4,737 (67.6%) to scip-typescript's
  4,731 and agrees on all 4,731. The release wheel grows from 40.6 MB to
  43.0 MB (macOS arm64, Python 3.13).
- `dagayn build --scip` indexes Python with an indexer dagayn ships
  (`crates/dagayn-scip-python`, on the ty checker from ruff `e139fbd6`, the
  commit the Python extractor's parser now also comes from; run as
  `python -P -m dagayn.scip_python` in a child process) and no longer looks
  for scip-python or `npx`. Its answer now replaces the extractor's, as Rust's
  and TypeScript's do. The project's environment is passed explicitly: the
  `.venv` in the project or an ancestor up to the repository root, else
  `VIRTUAL_ENV`. Without one, the project is indexed with a hint. On this
  repository the build settles 21,021 calls where scip-python settled 18,642,
  in 6.2 s and 646 MB instead of 16.2 s and 1.17 GB. On httpx it settles
  3,843 calls where scip-python settled 3,238, in 0.8 s instead of 3.7 s. Of
  25 changed edges checked by hand, 22 are corrections (`from ._models
  import *` re-exports, pydantic `model_*` calls); on the other 3, ty
  resolved nothing. In a project whose pydantic is installed only in its
  `.venv`, 37 calls into pydantic settle, against none with scip-python. A
  name with several definitions (a `try`/`except ImportError` import) is
  left `ambiguous`. The release wheel grows from 43.0 MB to 50.7 MB (macOS
  arm64, Python 3.13) and from 43.5 MB to 52.2 MB (Linux x86_64).
- `dagayn build` prints the build's warnings (a failed indexer, an index not
  applied, a post-processing pass that failed) as `WARNING:` lines on
  stderr; they were in the result but never shown. An indexer a signal ended
  is reported as `indexer killed by SIGABRT`, not `exited -6`.
- The Rust workspace targets 1.99.1 (the tsrs crates, which the TypeScript
  SCIP indexer will use, need 1.99). One lint new in 1.99,
  `needless_borrows_for_generic_args`, fired once and is fixed.

### Removed

- **Breaking:** the `dagayn-vscode` editor extension, its CI jobs (the
  extension build and the graph-schema check against it), its prek hook,
  and the Node and pnpm entries in the Nix devShell.
- **Breaking:** `generate_wiki_tool`, `get_wiki_page_tool`, and
  `dagayn wiki`, which wrote and read Markdown pages per community under
  `.dagayn/wiki/`. `architecture_analysis_tool(mode="overview")` answers the
  same questions without a file round trip.
- **Breaking:** `dagayn visualize` and its static exports (GraphML,
  Mermaid C4, SVG, Neo4j Cypher, Obsidian vault), with `dagayn.exports`,
  `dagayn.visualization`, the graph store's `entry_points_json`, and
  matplotlib from the `eval` extra. The HTML viewer it once served was
  already gone. Agents read the graph through the MCP tools instead.
- **Breaking:** `traverse_graph_tool`, the BFS/DFS walk from the best
  keyword match. `query_graph_tool` (`callers_of`, `importers_of`,
  `imports_of`) with `depth` gives the transitive chain from a node you
  name. The `traverse_graph` rows of the `query_performance`,
  `mcp_latency`, and `nplusone_count` benchmarks, the `dfs_lazy_fetch`
  scenario of `recent_changes_effects`, and the graph store's
  `get_local_subgraph`, which only that scenario called, go with it.
- **Breaking:** `find_large_functions_tool`, the line-count listing.
  `refactor_tool(mode="suggest")` reports oversized code as
  `complex_hotspot` findings with `line_count`. The graph store's
  `get_nodes_by_size`, which only that tool read, goes with it.
- **Breaking:** the `sdp_metrics`, `sdp_violations`, `sap_metrics`, and
  `sap_violations` modes of `architecture_analysis_tool`, with its
  `granularity`, `min_delta`, `min_distance`, and `dependency_profile`
  arguments, and the `dagayn sdp-metrics`, `detect-sdp`, `sap-metrics`, and
  `detect-sap` commands. The `unstable_dependency` finding of
  `mode="overview"` and `review_tool` names each dependency on a less stable
  unit with both units' instability and the SAP position of the unit
  depended on. The Python `dagayn.sap` module and
  `dagayn.architecture.compute_sdp_metrics` / `find_sdp_violations`, which
  only tests called, go with them.
- **Breaking:** `risk_score` and `review_priority_score` on each
  `changed_functions` row of `review_tool(mode="changes")`. The `findings`
  (`untested_change`, `unchanged_caller`, and the rest) name what to check;
  the score ranked nothing. Its computation (`GraphStore`'s
  `compute_change_risk_score` and `get_community_ids_by_qualified_names`)
  goes with it, which also drops a transitive-test lookup per changed
  function from each review.
- **Breaking:** hub and bridge centrality scores. Post-processing no longer
  computes betweenness or persists the `hub_scores` / `bridge_scores` (and
  `_code`) tables, its reply drops the `*_scores_persisted` counters, and
  graph schema 19 drops the four tables on open. Nothing read them since the
  `hubs` and `bridges` architecture modes went; the Python
  `dagayn.analysis` module (`find_bridge_nodes`,
  `persist_centrality_scores`), the `bridge_centrality_persisted_read`
  benchmark scenario, and the graph store's `persist_centrality_scores`,
  `persisted_hub_scores`, `persisted_bridge_scores`,
  `get_edges_incident_to_community_ids`, and `get_community_ids_by_node_ids`
  go with them.
- **Breaking:** the `dagayn-daemon` console script and its own argument
  parser (`dagayn.daemon_cli`), a second copy of `dagayn daemon`. Use
  `dagayn daemon start|stop|restart|status|logs|add|remove`; its `logs`
  takes `--follow` and `--lines` (the copy also accepted `-f` and `-n`). The
  handlers now live in `dagayn.cli.commands.daemon`.
- **Breaking:** `dagayn profile`, which ran another subcommand under
  pyinstrument, and pyinstrument from the `dev` extra. Nothing called it but
  its own CLI registration; run `pyinstrument -m dagayn ...` directly.
- **Breaking:** the `_hints` and `next_tool_suggestions` fields that 10.0.0
  meant to remove, which `list_graph_stats_tool`, `list_repos_tool`,
  `ensure_graph_tool`, and `cross_repo_search_tool` still returned. Those
  replies now carry no next-step list; the Tier 1 tools' `next` is
  unchanged. `make_response` no longer takes `hints` or
  `next_tool_suggestions`, and `dagayn.tool_surface` loses
  `suggestion_is_callable` and `filter_suggestions`.
- **Breaking:** the `impact` and `context` modes of `review_tool`, with its
  `max_depth`, `max_nodes`, and `max_lines_per_file` arguments. Measured on
  44 real commits, they added 11 actionable facts beyond `changes`, all also
  returned by `query_graph_tool(pattern="callers_of")` at a sixth of the
  characters (docs/plans/OPEN-MEASUREMENTS.md). Use `callers_of` with `depth`
  for a changed symbol's callers and `source_of` for its source. The skills,
  prompts, and reference that sent agents to the two modes now name those
  calls; the `token_efficiency` benchmark counts the `changes` reply, and
  `eval/run_review_modes_measure.py` goes with the modes it measured.
- **Breaking:** the `communities` and `community` modes of
  `architecture_analysis_tool`, with its `top_n`, `sort_by`, `min_size`,
  `community_name`, `community_id`, and `include_members` arguments. In a hand
  check of 35 communities on real repositories, 3 were useful; the declared
  units of `mode="overview"` already state the module boundaries
  (docs/plans/OPEN-MEASUREMENTS.md). The `community_summaries` table, which
  only `mode="community"` read, goes too: graph schema 20 drops it. Community
  detection itself stays, because `refactor_tool(mode="suggest")` weighs a
  function's callee communities and `get_minimal_context_tool` names the
  largest three. `eval/run_communities_measure.py` goes with the modes it
  measured.
- **Breaking:** the `undocumented_surface` finding of
  `refactor_tool(mode="suggest")`. 3 of the 18 it showed on real
  repositories were actionable; the rest were self-describing structs or
  types whose variants were already documented
  (docs/plans/OPEN-MEASUREMENTS.md). `suggest` now reports `unused_symbol`
  and `complex_hotspot`, and the refactor eval loses its two
  `undocumented_surface` cases.

### Fixed

- `apply_refactor_tool` keeps each line's ending. It read the files it
  edits with universal newlines and wrote them back with `\n`, so a
  one-identifier rename in a CRLF file rewrote every line of it. It now
  reads and writes the bytes as they are: in a CRLF file, a file with lone
  `\r` ends, or one that mixes them, only the renamed identifiers change,
  and the `dry_run` diff carries the same line ends that are written. Files
  with `\n` ends are edited as before (#180).
- A Go file is a test only when its name ends in `_test.go` (#240). The
  path rules of `review_tool`, the architecture overview, `tests_for`'s
  test inference, and refactor suggestions read any `test_*` file as a
  test, so testify's
  `http/test_round_tripper.go` (`package http`) was test code: its
  symbols were left out of untested and dead-code reports, and the
  overview lacked the unit edge `http` -> `mock`, whose only import is in
  that file. On testify v1.12.1 the overview now has 10 unit edges, all 10
  package-import pairs of the source (9 before). Test directories
  (`testdata`, `tests/`) still make a Go file test code. Every rule now
  defers to one Go predicate, `dagayn_parser::go_test_file`. The parser's
  rule read a `test_` prefix only at the repository root, where a
  `test_*.go` File node was `is_test`; the go extractor is now version 15.
- `review_tool`'s `tests_to_run` no longer names a helper of the tests as
  a test to run, and runs a Go benchmark with `-bench` (#255, item 1).
  Every function of a `_test.go` file is test code, and the finding listed
  each one a change reached, with a `go test -run` command that ran
  nothing for a helper or a benchmark. A helper is now replaced by the
  tests that reach it through test code within 3 calls; a helper no test
  is seen to reach (a testify suite method, which `suite.Run` calls by
  reflection) stays listed with a command that runs its package's or
  file's tests (`go test ./suite`). `Benchmark*` tests run with
  `-run '^$' -bench '^(..)$'`, or next to `-run` when the file has tests
  too; fuzz targets keep `-run`, which runs their seed corpus. The same
  leak hit Rust: a function under `tests/` is a `Test` node by its path,
  so an integration test's helper was named with a `cargo test` filter
  that matched no test; a Rust `Test` node that other test code calls is
  now a helper. On the G7 change commits (eval/g7_go), compress's 7
  findings named 2 helpers (`benchmarkEncoder`, `testFileLevelDictReset`)
  and ran `BenchmarkDeflate` with `-run`, and testify's suite method
  `SuiteTester.TestTwo` with `-run '^TestTwo$'`; now `benchmarkEncoder`
  gives the 27 benchmarks that call it, `testFileLevelDictReset` gives
  zlib's `TestWriterReset`, and every command runs its targets. The review
  eval is unchanged (tests_to_run 16 TP, 0 FP, 0 FN). The finding's claim
  now reads "N test(s) here test M changed function(s)", without
  "directly".
- `query_graph_tool` now says which calls a SCIP index settled (#264). The
  trust guidance in the skills, `AGENTS.md`, and the reference told agents
  to look for `resolved_by: "scip"`, but no reply returned it: the overlay
  recorded it on the edge and the replies dropped it. A `callers_of` or
  `callees_of` row whose call `dagayn build --scip` settled now carries
  `resolved_by: "scip"` at every detail level (a row folding several calls
  only when all were settled), as do those edges in a `full` reply; other
  rows are unchanged. On dagayn's own sources built with `--scip`, the
  index settled 81,028 of the 89,638 `CALLS` edges, 20,602 of them to a
  node (the rest to packages, which list no row); 27 of the 28 `callees_of`
  rows of `run_pattern` carry the field, and `minimal` replies on three
  heavily called targets fit as many rows as without it. The guidance now says where the
  field appears and that calls in files `dagayn update` re-parsed since the
  last `build --scip` do not have it.
- `query_graph_tool` on a node the graph has, with no edge of the kind
  asked for, no longer answers `zero_result_reason:
  "not_found_in_current_graph"` and guidance to refresh the graph. It
  answers `node_has_no_matching_edges`, and the summary says the node is in
  the graph and that nothing in it calls (imports, tests, ...) it, with the
  language's caveat; for `callers_of` it adds that a use as a value is not a
  call edge, so callers may be missing. A target the graph lacks still
  answers `status: "not_found"`. On dagayn,
  `callers_of(dagayn/cli/commands/build_handlers.py::handle_watch_command)`
  now says this; in the MCP snapshots, five empty `bridges_from` and
  `importers_of` replies change (#195).
- `get_minimal_context_tool` without `changed_files` detects the change
  against `base` as `review_tool(mode="changes")` does, as its description
  said, and returns `changes` and `key_entities`; with no change the summary
  says "No changed files against <base>.", and `changed_files=[]` still
  skips the analysis. It treated an omitted list as empty, so a review task
  got the largest communities instead of its diff (#191). On dagayn with 5
  changed files the call takes 0.71 s instead of 0.20 s; above 100 files
  it still says to run `review_tool` instead.

- `dagayn build --scip` no longer takes a call's target from a later line
  when the call's own line calls the name and the index has no reference
  there. The overlay searches the next eight lines for a chain the
  extractor records at its first line; for a Go builtin or conversion,
  which scip-go gives no occurrence, it took the next line's method of the
  name. On klauspost/compress, fill mode no longer binds `uint32(..)` to
  `readBuf.uint32` / `writeBuf.uint32` (3 edges), or confirms 11
  `err.Error()` calls from a later `t.Error(..)`; with Go authoritative,
  4 `len(..)` calls no longer move to `hcode.len`. A variable of the name on
  the edge's line (`let entry = map` before `.entry(..)`) does not stop
  the search. The Rust and TypeScript overlays move no edge on dagayn's own
  sources and tstodon. The Python overlay now leaves 55 calls on dagayn's
  own sources that ty gives no reference, which it had settled from another
  line's call of the name; 47 keep their target at `MEDIUM`, and of the 8
  whose target changes, 4 were wrong (`graph.close()` taken for a later
  `emb_store.close()`) and 3 right by chance
  (docs/plans/GO-SUPPORT-MEASUREMENTS.md, G6).
- `tests_for` no longer lists a test double's method as a test of the
  method it shares a name with (#254). The Go and Rust extractors mark
  every declaration in test code `is_test`, and the heuristic took each
  such Function as a test. On testify, `tests_for` on `CollectT.Errorf`
  returned the `Errorf` methods of 10 test doubles and no test. A Function
  in test code is now a test candidate only when its name looks like a
  test, the same rule as for other code; tests are `Test` nodes. This
  removes 173 test-code Functions from the candidates on testify and 153
  on klauspost/compress. `test_reach`, `dead_code`, and test reach do not
  change. G7 found the defect (eval/g7_go/RESULTS.md).
- A Go method used as a value is in the graph, and `callers_of` names the
  place (#235, Go only). klauspost/compress stores its step function with
  `d.step = (*compressor).storeFast` in `compressor.init` and calls it as
  `d.step(d)`. `callers_of` on `storeFast` returned 0 rows, and G7's agents
  searched for the callers themselves (eval/g7_go/RESULTS.md, defect 1).
  A method expression (`(*T).m`, or `T.m` for a type of the file) is now a
  REFERENCES edge to the method, bound like a typed call. The go extractor
  is now version 14. For a Go target, `callers_of` lists these places with
  `relation: "references"` (`"calls,references"` for a node that does
  both) and says that calls through the value are not edges; `depth > 1`
  does not walk on from a place that only stores the method. `tests_for` follows them: `storeFast` is now reached by
  `TestDeflate` in 2 hops, where before no test reached it. On compress, 12
  method expressions become edges, and 6 methods leave the `dead_code`
  candidates (the dead list stays empty). testify has no method
  expressions, and its test reach does not change. Other languages record
  such references but `callers_of` does not list them yet. A method value
  (`d.storeFast` without a call) and a call through the field are not
  edges.
- A Go call without a selector no longer binds to a method of the same
  name. Go reaches a method only through a selector, but same-file
  resolution bound `Equal(a.t, ...)` in testify's forwarder
  `Assertions.Equal` to the method itself, `compressor(method)` in
  klauspost/compress's `Writer.compressor` to that method, the conversion
  `uint64(n)` to `writeBuf.uint64`, and a local closure `write` to
  `Writer.write`, all at `EXTRACTED`. Such a call now keeps its bare name
  for resolution across the package, which binds testify's 310 forwarders
  to the package's functions; a closure stays unresolved with
  `callee_local`. The go extractor is now version 13. Found by comparing
  with scip-go (G6 of the first-class languages plan): on testify,
  dagayn's node edges now agree with scip-go on 4,813 of 4,836, up from
  4,503 (docs/plans/GO-SUPPORT-MEASUREMENTS.md, G6).
- A call of a TypeScript module constant whose value is a call
  (`parseRow(raw)` for `const parseRow = schemaResult(RowSchema)`) reaches
  a node when the constant's own file calls it, exported or not (#239). The
  constant is a `Function` node (`binding_role: "call_result"`, TypeScript /
  JavaScript extractor 14). A constant no call in its file names stays
  data, which keeps schemas such as `const RowSchema = z.object(..)` out.
  A call of a shorthand member of a program-scope object
  (`IpBlock.matches(ip)` for `export const IpBlock = { schema, matches }`)
  targets the function the member names, in the module and from its
  importers. On tstodon 57 CALLS
  edges reach the 35 new constants, all confirmed under `dagayn build
  --scip`; 6 shorthand calls reach their function; 4 calls of a local
  `parseRow` no longer go to another module's `parseRow`; and the test
  reach of `wireState` is now right. A constant that only other files call
  (`parseStreamEnvelope`, 3 edges) still has no node. cfwdon does not
  change.
- A call of a call-valued member of an exported TypeScript object
  (`IsoInstant.parse(x)` for `export const IsoInstant = { schema, parse:
  schemaResult(schema) } as const`) reaches a node (#228). The member is a
  `Function` node (`member_role: "call_result"`) and the object a container
  (TypeScript / JavaScript extractor 13), in a named export and the objects
  nested in it; a module-private object or an `export default` object keeps
  such members as data. A companion `type IsoInstant` merges into the
  container, as it already did for an object with a method, so type
  references keep their target. On tstodon 126 CALLS edges move onto the 57
  new members, in the plain build and under `dagayn build --scip` alike
  (TypeScript CALLS to a node 33.14% to 33.61%); the indexes confirm 122 of
  them, and the edges whose SCIP definition no node held go from 128 to 6
  (shorthand members such as `IpBlock.matches`). cfwdon's TypeScript edges
  do not change.
- A Go method called on the first named result of a function
  (`func openFile(..) (rc io.ReadCloser, ..)`, then `rc.Close()`) is no
  longer bound to a repository type of the same name: the result's type is
  read without its name. On compress v1.20.1 this removes 9 edges into
  `zip/reader.go::ReadCloser.Close` that scip-go says are `io.Closer`'s.
- Rust code run through a derived constructor, or through a type that
  another crate also names, is no longer reported untested. A call of an
  associated function (`Names::default()`, `names::Names::<T>::new()`)
  now gives a type reference to its type (Rust extractor 27), so test
  reach goes from it to the type's trait methods, as it already did from a
  struct literal. A call on a named type now binds to the type's method in
  a file the caller sees, not stays ambiguous because another crate
  declares a type of the same name (`Namer::new()`). On this repository
  the change adds 453 references and moves no other edge; Rust test reach
  goes from 0.442 to 0.445 untested precision (`GraphLock.drop` is now
  reached), and Python test reach does not change. With PR #230's
  `dagayn-scip-python` crate as first written, untested precision goes
  from 0.393 to 0.442, over the 0.43 floor.
- The bundled TypeScript indexer no longer aborts on a module-level
  destructuring declaration (`export const { a, b } = ...`,
  `const [first] = ...`). It named the declaration by its pattern, which the
  tsrs AST cannot print; the elements are now the declarations, named
  `a.`, `b.`, and `first.`. `dagayn build --scip`
  over dagayn's own `tests/fixtures` aborted on one such line.
- A SCIP symbol with an empty package name gives a call no external target
  (#219). scip-typescript named a package it resolved through a pnpm
  realpath `.`, and the overlay wrote 2,278 CALLS edges to the package `''`
  on one workspace; such an edge now stays as resolution left it.
- A call into a workspace package of the repository is the package's node,
  not an external package. The overlay settles a language's indexes with
  their definitions pooled (`GraphStore::apply_scip_overlays`): a project's
  index names a workspace package's symbols without defining them (the
  package's files are not the project's), and the overlay read that as a
  definition outside the repository, so an authoritative project overlay
  moved calls the root's overlay had settled to a node onto the package. On
  the pnpm workspace above, 495 edges in `packages/` and `e2e/` were at
  `@tstodon/core` or `@tstodon/domain` and are now at the node of their
  definition (every one in that package's directory, with the symbol's
  name), 80 more whose definition no node holds (methods of an object a
  function returns) are left unresolved instead of moved to the package,
  and the 3 edges whose callee no index defines (`indexOf` and `slice` of
  `globalThis`, hono's `fetch`) still move. A document outside its project
  (`packages/worker/` indexing `../../worker-configuration.d.ts`) is the
  file the graph parsed, not `packages/worker/../../...`, so its definitions
  pool with the root index's instead of making every symbol of the file
  ambiguous.
- What pydantic calls is reached from the tests that use a model, and
  dead_code reports a model's unused methods (python extractor 17). A
  function passed to a call at a module's top level records `import_time`
  as the call does, so the validator of `EvenInt = Annotated[int,
  AfterValidator(check_even)]` is reached by the module's importers. A
  model's field annotation is a REFERENCES (`relationship_role:
  field_type`) to each repository class it names, so a class used only as
  a field type reaches its `__get_pydantic_core_schema__` and validators.
  `User.model_validate(raw)` (and `model_validate_json`,
  `model_validate_strings`, `model_construct`, v1's `parse_obj` and
  `parse_raw`) and `Box[int](..)` call the class, when it is a top-level
  class of the file or a capitalized name imported from the repository
  (`handlers[key](x)` calls nothing). `model_post_init` runs with its class
  like a dunder. dead_code no longer leaves out every method of a direct
  `BaseModel` / `BaseSettings` subclass, nor every method of a subclass of
  one as a possible override: a method of a class whose bases resolve to
  pydantic model bases imported from pydantic is left out only when
  pydantic calls it (a validator, serializer, property, dunder, `model_*`,
  or v1's API) or a repository ancestor defines it. On a 22-def pydantic
  fixture, test reach and dead_code answer 22 as expected (15 before), and
  review flags 2 untested changes (7 before, 5 of them wrong). On dagayn's
  own graph the test-reach eval's untested precision rises from 0.839 to
  0.933, recall goes from 0.656 to 0.642, and tested precision from 0.948
  to 0.947; `RefactorErrorResponse` and 7 other classes built only through
  `model_validate` gain their caller. dead_code reports nothing new on
  dagayn or the full-stack FastAPI template.
- Calls written in Rust `macro_rules!` bodies are edges (rust extractor
  26). tree-sitter keeps a body as tokens, which no pass read, so
  `crates/dagayn-parser/src/parsers.rs` reached none of the 28
  `dagayn_grammars` constructors it calls as `dagayn_grammars::$language()`.
  Each invocation of a macro the file defines now matches the first rule
  whose pattern accepts its arguments and adds the calls its metavariables
  complete, from the invocation's caller at its line (`macro_expansion`);
  the paths the body spells out are called once from the definition
  (`macro_body`), `$crate` read as `crate`. Only flat rules are matched
  (literal tokens, delimited groups, `$name:fragment`); a repetition, or a
  name the file defines twice, expands nothing. A method on a variable of
  the expansion, `Self`, and a pattern (`Some(x) =>`) are no calls. In any
  macro's tokens, an attribute (`#[derive(Debug)]`) is no longer a call, a
  primitive or `default` starts a path (`i64::from` was a bare `from`,
  `default::f()` a bare `f`), and `<T>::f()` is no call of a bare `f`.
  Full builds of copies at the same commits: dagayn's CALLS 84,115 ->
  84,154 (dagayn-parser -> dagayn-grammars 0/28 -> 28/28 in the component
  measurement), cfwdon's 57,046 -> 57,120 (13 notification collectors
  invoked through `collect_notification_batch!` inside `try_join!`),
  purecrate-ts's 67,934 -> 68,020 and 6 more TESTED_BY; 30 added edges
  checked against source, all right. The eval gates do not move (Rust
  `untested_change`: 3,023 functions, untested precision 0.438, recall
  0.27, tested precision 0.947 with both extractors).
- Rust visibility is recorded as declared (rust extractor 25). Functions,
  methods, and modules now carry it in `modifiers` as types did, and
  restricted visibility is kept as written (`pub(crate)`, `pub(super)`,
  `pub(self)`, `pub(in path)`) instead of reading as `pub`; a private item
  has none. A trait's items and the methods of an `impl Trait for Type` take
  the trait's visibility when the trait is declared in the same file
  (docs/SCHEMA.md). Production Rust nodes on the four measured repositories:
  dagayn's functions are 320 `pub`, 426 `pub(crate)`, 280 `pub(super)`, and
  2,246 private (all had none), and of its 162 `pub` types 92 were
  restricted (70 stay `pub`); cfwdon keeps 91 of 447 `pub` types and has 238
  `pub` functions of 4,037; purecrate-ts keeps 305 of 336 and has 650 of
  2,438. Dead-code analysis no longer treats a `pub(crate)` or `pub(super)`
  item as a possible public API (it had lowered such a candidate to low
  confidence), and it recognizes the items of a `pub(super)` or `pub(in
  path)` trait as trait methods. A `#[wasm_bindgen] impl` exports only its
  `pub` methods, not its `pub(crate)` ones. Dead-code reports on the four
  repositories do not change, and the eval gates hold (Rust
  `untested_change`: 3,005 functions, untested precision 0.438, recall
  0.271, tested precision 0.947; main 3,003 / 0.438 / 0.27 / 0.946).
- Only a test attribute makes a Rust function a test: an attribute whose
  path ends in `test` (`#[test]`, `#[tokio::test]`) or names a test macro
  (`#[rstest]`, `#[test_case(..)]`, `#[wasm_bindgen_test]`), or a `cfg`
  that holds only under test (`#[cfg(test)]`, `#[cfg(all(test, ..))]`). Any
  attribute whose text contained `test` used to count, so `#[cfg(not(test))]`
  and `#[cfg(any(test, feature = ".."))]` functions were `Test` nodes, and so
  were dagayn-py's `count_nodes_by_name` and `detect_entry_points_json`
  through `#[pyo3(signature = (.., include_tests = false))]`. Those two are
  the only nodes that change kind on the four repositories.
- A Rust file compiled only under test is test code, whatever its name:
  the target of a `#[cfg(test)] mod name;` declaration (with `#[path]`, or
  `cfg(all(test, ...))`), and every module below one, in each crate that
  compiles it. Every node of such a file is `is_test` and its functions are
  `Test` nodes, as in a `tests/` directory; the types and closures of a
  `tests/` file are `is_test` too (rust extractor 24). These files were
  production code unless their name matched a test pattern, so
  `src/tests.rs` or `terraform_bridges_tests.rs` helpers counted toward
  unit edges and could be reported by `untested_change`. Reclassified: 42
  files (302 nodes) in dagayn, 37 (54) in cfwdon, 3 (18) in purecrate-ts.
  The architecture overview drops dagayn-graph → dagayn-parser, which only
  `terraform_bridges_tests.rs` made, and lighter edges such as dagayn-tools
  → dagayn-build (55 → 52 calls) and purecrate-emit-ts → purecrate-ir (478
  → 429 calls). The `untested_change` gates do not move: the Rust gate's
  functions go from 3,002 to 2,998 (the seven helpers of
  `terraform_bridges_tests.rs` leave; untested precision 0.445, recall
  0.266, tested precision 0.945 before and after), and Python's stays at
  0.839 / 0.656 / 0.948. SAP still counts a unit's tests by design.
- A name-matched (bare) target never lands on a node of another language
  family (Rust; JavaScript/TypeScript; Python; C/C++/Objective-C; the JVM
  languages; each other language alone). This covers the SAP/SDP name
  fallback, the `callers_of` / `inheritors_of` fallback, dead-code
  liveness, and bare-name call binding through a namespace two languages
  share. Rust `impl From for Prim` had counted as a dependency on the
  TypeScript method `Field.From`, and Rust `impl PartialOrd` as one on a
  TypeScript node; SAP also matched external imports by name (`use
  quote::ToTokens` on an examples node `quote`, Python `import json` on a
  Rust test function `json`), which the SDP finding already did not.
  purecrate-ts's `examples` goes from Ca 5 to 0 and `purecrate` from Ca 2
  to 0; `callers_of` for cfwdon's Rust
  `RemoteStatusFederatedEmojisPreload.get` drops 14 TypeScript callers of
  `Map.get`. Stored edges are unchanged on dagayn, cfwdon, purecrate-ts,
  and tstodon, and the 1119 PyO3 calls from Python into dagayn-py remain.
- TypeScript / JavaScript imports of a workspace package by its name
  (`import { x } from "@scope/pkg"` in a pnpm, npm, or yarn workspace)
  resolve to the package's files through its `package.json` `exports`,
  `types`, `module`, `main`, or `index.*`, after tsconfig `paths`. They
  were external, so every cross-package call, import, and type use pointed
  at the package string. On tstodon (pnpm, three packages) the 888 edges
  that targeted `@tstodon/*` strings (573 calls, 314 imports, 1 reference)
  are gone: 495 calls, 314 imports, and 296 type references now reach real
  nodes, and the architecture overview's unit edges carry weights (worker
  to domain 129 calls, worker to core 118, domain to core 101) instead of
  only the manifest-declared dependencies. cfwdon, with no workspace
  manifest, is unchanged.
- An imported `extends` / `implements` base resolves through the import,
  re-exports included, to its declaration. The bare-name pass sees only the
  files a file imports directly, so a base re-exported by a package barrel
  stayed unresolved.
- A call on an imported `PascalCase` value whose member the graph has no
  node for (`IsoInstant.parse(..)` with `parse: schemaResult(schema)` in an
  object) keeps that receiver (`receiver_type`) instead of being taken for
  the standard method of the same name: on tstodon, 75 cross-package calls
  would have landed on `globalThis` (`Date.parse` / `JSON.parse`) once
  their package resolved. The same applies to such calls within a package.
- `refactor_tool(mode="suggest")` no longer lets one file fill every
  `unused_symbol` slot: each file's first finding comes before any file's
  second, in the dead-code report's order otherwise. On purecrate-ts the 10
  shown came from one survey corpus file (`corpus/patterns.rs`); they now
  come from 7 files, 2 of them from that one.
- `flow_tool(mode="entry_points")` and `review_tool(mode="affected_flows")`
  no longer stop at a `handle_*` helper that something calls: a
  conventional entry name counts only when nothing calls the function. For
  cfwdon's `generate_entity_id` the default 10 were all inbox `handle_*`
  helpers; the reply is now the two real ways in, `scheduled` and `fetch`.
  On the 17 hand-judged targets of `eval/run_flow_entry_measure.py`,
  precision at the default limit went from 0.776 to 0.976 and recall from
  0.712 to 0.750 (0.727 to 0.786 per target); at limit 50, precision 0.793
  to 0.978 with recall unchanged at 0.846. The flow eval's
  `pos_nearest_entry` case now expects `main`, with the handler in its
  chain, and a new `pos_uncalled_handler` case keeps `named_entry` gated.
- `cross_repo_search_tool` keeps each repository's `exactness`
  (`exact_match_count`, `ambiguity`, `source_arm`), keyed by repository
  alias. Merging by score dropped it, so the reply no longer said which
  repository defines a name (docs/plans/OPEN-MEASUREMENTS.md).
- SAP counts structs, enums, records, `TypedDict`s, and unions toward a
  unit's types (`Nt`), so the `abstractness` and `distance` that
  `unstable_dependency` gives as evidence describe Rust, Go, Swift, C#, and
  Kotlin units. A crate of 2 traits and 8 structs (`dagayn-mcp`) read as
  wholly abstract (1.0); it now reads 0.2. A unit of data types only is no
  longer SAP-inapplicable (docs/SAP-METRICS.md).
- `dagayn` refuses to open a graph whose schema is newer than it supports,
  naming both versions, instead of recreating tables a later migration
  dropped and writing into it.
- `bridge_touched` fires only when the edit changes a line of the bridged
  attribute (`attr_lines`: the `handler`, or the module input feeding it).
  It fired on any edit to the block, such as a Lambda's `runtime` bump. A
  file whose changed lines are unknown still counts as changed throughout.
  On 39 commits of the real-repository eval, the 3 findings on unrelated
  edits go to 0.
- A Terraform path becomes a bridge only when it names code in the tree:
  an indexed code file, a directory with indexed code files, or a
  committed archive. Zips a build writes, Dockerfiles, and
  `requirements.txt` were HIGH bridges. The value stays on the block node
  (`terraform_values`).
- An unresolved Terraform handler is stored at LOW (0.2) instead of HIGH.

## 10.0.0 — 2026-10-12

Breaking: the replies drop the next-step and diagnostic fields that `next`
replaced, and several deprecated modes, tools, and stored flows are gone
(see Removed). New in this release: whole-answer help for agents
(`imports_of` with `depth`, `import_kind`, `path_prefix`, `files` on a cut
answer, `architecture_analysis_tool(mode="import_cycles")`) and better call
resolution for Rust (field receivers, paths in code) and TypeScript
(untyped parameters, no name binding of common member names). The Rust,
JavaScript / TypeScript, and Markdown extractor versions move (rust 23,
javascript 11, markdown 3), so the first update after upgrading re-parses
those files; no manual rebuild is needed.

The changes were driven by pre-registered agent experiments (dagayn-video
`experiment_*`, Claude Haiku 5.5, 100 runs each): on Rust questions an
agent with dagayn used 0.74x the tokens and 0.61x the time of one without
(E13), on TypeScript 0.65x the time (E15), both at equal accuracy.

### Added

- `query_graph_tool(pattern="imports_of")` takes `depth` (1 to 6) and walks
  forward, as `importers_of` walks backward: what a file reaches, with
  `depth` and `via` on each row past hop 1 and a `reachability` object.
- `importers_of` and `imports_of` rows of Markdown edges carry `import_kind`
  (`directive` or `link`), and an `import_kind` argument follows only one of
  the two, during the walk. On this repository the directive-only
  `importers_of("docs/USAGE.md", depth=6)` returns the 36 files a directive
  chain reaches; without the filter it returned 54, links included. A Python
  import that a lazy-export table names carries `import_kind: "lazy_export"`,
  and the closed-answer sentence on Python imports no longer claims that
  imports by string are never edges. `import_kind` stays at
  `detail_level="minimal"`, and a merged row whose file both links to and
  declares a directive on the target names both (`directive,link`).
- `import_kind="statement"` on `importers_of` / `imports_of` follows only
  import statements, leaving out lazy exports and Markdown edges. The
  closed-answer sentence under `import_kind="lazy_export"` no longer says
  only Markdown links were followed.
- `query_graph_tool` takes `path_prefix`: only rows (and `files`) whose file
  starts with it are kept, after the walk, so a chain through files outside
  it still counts.
- A `query_graph_tool` answer cut to fit lists, in `files`, the files of
  every row it found (up to 200; 60 at `minimal`), and its summary says how
  many: a which-files question gets its whole answer from one call.
- `architecture_analysis_tool(mode="import_cycles")` lists every simple
  import cycle between files, directories, or declared units (`scope_kind`),
  narrowed by `unit_filter` and `import_kind`, with one import per hop at
  `detail_level="standard"`. On dagayn 8c2414a, the directory-level answer
  for `dagayn/` with `import_kind="statement"` equals the 15 cycles of the
  agent experiments' answer key; agents had no tool for this and wrote their
  own scripts.
- Rust: a method call on a field of a value whose type is known
  (`node.file_path.as_str()`, the struct declared in another file) resolves
  through the struct's declared field types; struct nodes carry
  `field_types`. On dagayn's own crates the callers of
  `FilePath::as_str` went from 3 of 9 files to 8.
- Rust: a path written in code without a `use` (`crate::architecture::
  Snapshot::read(..)`, `&super::util::Scope`) makes the file an importer of
  the file it reaches, with `import_kind: "path"` (and
  `import_kind="path"` selects them). These edges do not widen which names a
  file sees for call resolution.
- JavaScript / TypeScript: a call on a parameter the code gives no type
  (`app.get('/', (c) => c.req.text())`) resolves when exactly one class of
  the repository has every member the function uses on that parameter, and
  the members on the way have declared return types (`get req():
  HonoRequest`); such edges carry `inferred_from: "member_shape"`. A single
  member that the standard objects also have (`text`, `json`, `get`, ...)
  is not enough.
- `eval/run_agent_tokens_eval.py`: what an agent spends on a whole task with
  a dagayn build. It runs Claude Code headless on five questions about
  dagayn 4.15.0 (answer key in `eval/agent_tokens_tasks.json`) for two
  setups and reports the token ratio, turns, dagayn calls, replies over 8K
  characters, and exact matches, with an optional `--gate`. It needs the
  `claude` CLI, so it is not run in CI.
- `dagayn eval --benchmark flow_completeness` scores the detected entry
  points directly, and the `query_performance` and `nplusone_count`
  benchmarks drop their stored-flow scenarios.

### Changed

- The MCP server instructions and `get_minimal_context_tool`'s description
  send an agent to it when the task names no node or file, or the graph may
  be stale, instead of "Start every task with" / "Call this first". An agent
  that followed them called dagayn twice where once answered. The
  instructions now name the task's tools first and the orient tool last.
- `query_graph_tool`'s description says what each `detail_level` keeps and
  that a complete list never needs `"full"`.
- A closed `callers_of`, `callees_of`, `importers_of`, or `imports_of`
  answer (nothing cut by the output budget or the depth, no unresolved
  endpoints) ends its `summary` with "No (direct) caller the graph records
  is missing" and names what the graph does not hold for the target's
  language (for Markdown, that links and dependency directives both count),
  so an agent stops re-checking a list the graph already completed.
- The installed instructions (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, and
  the other platforms' files) drop the default-tools table and the trust
  tiers: the tool descriptions say what each tool does, and
  `get_docs_section_tool(section_name="trust")` ranks the evidence. Skills
  no longer repeat the workflow the instructions already carry, and the
  tool descriptions drop their `Trust:` paragraphs. Together about 4K
  characters less in every session, and 1.2K less per skill read.
- The closed-answer sentence on Rust callers says which method calls are
  not edges (receivers the code does not type: closure parameters, loop
  variables, untyped locals), instead of naming only run-time dispatch; on
  Rust importers it says paths in code count and paths inside macro
  arguments do not.
- A `query_graph_tool` answer the output budget cut says so in its summary
  (`Showing 22 of 89 rows`), and at `detail_level="minimal"` its `next`
  starts with the same call at `"standard"`. Agents that got a cut minimal
  list with an empty `next` walked the graph one hop at a time instead.
- A Markdown dependency directive counts anywhere in a section, outside
  code, when the comment opens a line: one right after a list item was
  inline HTML to the grammar and was dropped.
- JavaScript / TypeScript: a call of a member name the standard objects
  also have (`res.headers.get(..)`) on a receiver of unknown type is no
  longer bound to a same-named member of the repository by name. On Hono
  (`src/`), method-call precision against the TypeScript checker went from
  0.72 to 0.95 and recall from 0.67 to 0.70; the callers of `Context.get`
  from 26 files (8 right) to 14 (all right) of 15, and of
  `HonoRequest.text` from 1 to 6 of 7.

### Removed

- The `install-dagayn` and `semantic-search` skills. An agent that has
  dagayn's skills already has dagayn installed, and the search tool's reply
  says how it ranked; the install-specific search guidance now lives in
  `build-graph`, and `get_docs_section_tool(section_name="embeddings")` has
  the embedding modes. `dagayn install` removes the copies it left behind.
- **Breaking:** `architecture_analysis_tool`'s `hubs`, `bridges`,
  `knowledge_gaps`, `surprising_connections`, and `adp_violations` modes,
  their `min_cycle_size` and `max_cycle_length` arguments, and
  `dagayn detect-adp`, deprecated in 8.0.0. The overview replaces them: each
  unit's `surface` for hubs and bridges, `untested_core` and
  `refactor_tool(mode="suggest")` for knowledge gaps, `unit_edges` for
  surprising connections, and `import_cycle` for ADP cycles.
- **Breaking:** `get_suggested_questions_tool`, deprecated in 8.0.0, and the
  graph store's `generate_suggested_questions_json`. The architecture
  overview's `findings` replace it.
- **Breaking:** `refactor_tool(mode="suggest")` at `detail_level="verbose"`
  no longer returns the size-based `suggestions`, `work_packs`, `guidance`,
  `total`, `truncated`, and `counts_by_type`, deprecated in 9.0.0; verbose
  is the findings without the output budget. `limit` applies to `dead_code`
  alone.
- **Breaking:** `review_tool(mode="changes")` at `detail_level="verbose"` no
  longer returns the score-first fields deprecated in 8.0.0
  (`analysis_summary`, `risk_score`, `review_priority_score`,
  `score_semantics`, `review_priorities`, `test_gaps`, `test_gap_evidence`,
  `changed_edges`) or `next_drill_downs`, and no longer computes them: the
  blast-radius summary and the test-gap scan are gone. Each changed
  function keeps its `risk_score`. `dagayn eval --benchmark
  guidance_precision`, which scored those fields, goes with them.
- **Breaking:** `architecture_analysis_tool(mode="overview")` at
  `detail_level="verbose"` no longer returns the community health report
  deprecated in 8.0.0 (`communities`, `cross_community_coupling`,
  `cross_community_edges`, `warnings`, `architecture_health`,
  `stable_component_policy`); verbose is the map and its findings with the
  graph-wide `answerability`. The hub, bridge, knowledge-gap,
  surprising-connection, and ADP-cycle analyses behind it go too.
  `mode="communities"` and `mode="community"` are unchanged.
- **Breaking:** stored flows, deprecated in 9.0.0. `flow_tool` answers
  `mode="entry_points"` only, and it is the default; `sort_by`, `kind`,
  `flow_id`, `flow_name`, and `include_source` go with `mode="list"` and
  `mode="get"`. The full post-process no longer traces flows, so
  `flows_detected`, criticality, `flow_snapshots`, the visualization
  export's `flows`, `run_postprocess_tool`'s `flows` argument, and
  `dagayn postprocess --no-flows` are gone. Schema version 18 drops the
  `flows`, `flow_memberships`, and `flow_snapshots` tables the first time a
  graph is opened; nothing needs rebuilding. `dagayn update --skip-flows`
  still works and skips community detection, so installed hooks keep
  running.
- **Breaking:** `review_tool(mode="changes")` no longer returns
  `affected_flows` or `affected_flow_count`, and each changed function's
  `risk_score` no longer weighs flow membership.
  `review_tool(mode="affected_flows")` lists the entry points that reach the
  change, and its verbose `affected_flows` and `total` are gone.
- **Breaking:** `graph_health.answerability` is `[communities, test_edges,
  reportable_cross_artifact_edges, unresolved_cross_artifact_ratio]`, and the
  `missing_flows`, `missing_flows_table`, and `stale_flow_memberships`
  reason codes and counts are gone; a graph without stored flows no longer
  loses 0.15 of its score.
- **Breaking:** the Tier 1 tools no longer return `_hints`, `next_action`,
  `exactness.next_action`, `next_drill_downs`, `next_tool_suggestions`, or
  `deprecated_fields` at any detail level, deprecated in 9.0.0; read `next`.
  The hint engine behind `_hints` (`dagayn.hints`, `_core.HintSession`)
  goes with them. The other tools (`list_graph_stats_tool`,
  `ensure_graph_tool`, and the rest of the advanced surface) keep their
  `_hints`.

## 9.0.0 — 2026-10-09

The default replies of the six Tier 1 tools change shape: they end with
`next`, and the earlier next-step and diagnostic fields move to
`detail_level="verbose"` for one release. The Python, Rust, Markdown, C#,
and Terraform extractor versions move (python 16, rust 22, markdown 2,
csharp 8, terraform 2), so the first update after upgrading re-parses those
files; no manual rebuild is needed.

### Added

- Every reply of `get_minimal_context_tool`, `semantic_search_nodes_tool`,
  `query_graph_tool`, `review_tool`, `flow_tool`, `architecture_analysis_tool`,
  and `refactor_tool` ends with `next`: at most three calls with complete
  arguments and a `why`, or `[]` when the answer is complete.
  `get_minimal_context_tool` starts the task's workflow (syncing the graph
  first when it must), a search reads its first hits, a query reads what it
  found, and review, architecture, and refactor make their first findings
  runnable. A transitive query stopped at its depth and a rename preview say
  in `next` what only the older fields said. A test follows `next` from 26
  calls on a fixture and holds each reply to its budget.
- An ambiguous target in `query_graph_tool` or
  `flow_tool(mode="entry_points")` answers with `status="ambiguous"` and one
  retry per candidate in `next`, production code first.
- `unstable_dependency` finding: `architecture_analysis_tool(mode="overview")`
  lists every declared unit that depends on a less stable one, and
  `review_tool` lists the ones the change introduces. Each names the imports
  behind the dependency, both units' afferent and efferent counts and
  instability, and the SAP position of the unit depended on where SAP
  applies. Gated in CI at precision and recall 1.00 on five review and three
  overview cases.
- A test can declare the code it exercises when the call graph cannot follow
  the dispatch (a tool picked by name): `// dagayn: tests <path>::<symbol>`,
  in any language whose comments dagayn reads, makes it a direct test for
  the graph's test lookup,
  `tests_for`, `untested_change`, and `tests_to_run`. Rust comments now carry
  `dagayn:` directives, and a directive must open its comment.
- `query_graph_tool(pattern="tests_for")` answers with `test_reach`: the
  `nearest_test` as `untested_change` counts it, `hops`, `counts_as_tested`,
  and the language's `hop_limit` (`null` for Rust, 4 elsewhere).
- `eval/run_test_reach_eval.py` scores `untested_change` against a test run's
  coverage (a pytest-cov JSON report or a `cargo llvm-cov --json` export).
  CI gates Python (untested precision 0.864, recall 0.691, tested precision
  0.952 here) and Rust (0.387, 0.237, 0.944). The Rust untested precision is
  low: of the Rust functions called untested, most ran, through dispatch the
  graph cannot see, so read a Rust `untested_change` as a hint.

- `flow_tool(mode="entry_points", target=...)` answers which entry points
  reach a symbol, each with one shortest call chain: `main`, framework
  handlers, FFI exports, conventionally named entries, uncalled functions,
  module-level scripts, and methods nothing calls statically
  (`dispatched_method`, reached through a trait, interface, or framework).
  The search stops at the nearest entry point on each path, never walks
  test code, and reads no stored flows, so it answers on a graph built
  without flows. `limit` defaults to 10 here. The target itself is listed
  only when nothing calls it. FastMCP-style `@mcp.prompt` and
  `@mcp.resource` decorators count as framework entry points, for the
  stored flow trace too. See `docs/plans/FLOW-TOOL-TARGET.md`.
- `flow_tool(mode="entry_points")` without a `target` lists the
  repository's entry points per declared unit (crate, package, module),
  counted by kind, with the first `limit` of each unit. A file counts as a
  `module_level` entry only in a language whose top level runs and only
  when it calls the repository's own code.
- The store's `entry_points_json()` returns every entry point with its
  kind; the visualization export adds it as `entry_points`.
- `eval/run_refactor_eval.py` scores `refactor_tool(mode="suggest")`
  findings (`unused_symbol`, `complex_hotspot`, `undocumented_surface`) on
  9 fixture cases, including cases with a commit history; CI gates it like
  the review and architecture evals. See
  `docs/plans/REFACTOR-TOOL-TARGET.md#baseline`.
- `eval/run_flow_eval.py` scores the entry points on 13 fixture cases per
  entry kind and checks every chain hop against the built graph; CI gates
  it like the review and architecture evals.

### Deprecated

- `flow_tool(mode="list")` and `mode="get"` read stored flows and are
  removed after one release, with criticality, `flow_snapshots`, the
  visualization export's `flows`, and the flow trace in the full
  post-process. Their replies carry a `deprecation` notice; use
  `mode="entry_points"`.
- `_hints`, `next_action`, `exactness.next_action`, `next_drill_downs`, and
  `next_tool_suggestions` are removed from the Tier 1 tools after one
  release; until then they are returned only at `detail_level="verbose"` and
  listed in `deprecated_fields`. Read `next` instead.

### Changed

- **Breaking:** below `detail_level="verbose"` the Tier 1 tools no longer
  return `_hints`, `next_action`, `exactness.next_action`,
  `next_drill_downs`, or `next_tool_suggestions` (see Deprecated), nor
  `_runtime`, `called_subtool`, `guidance`, or search's `embedding_health`;
  `_repo` names only `repo_root`. `get_minimal_context_tool` always replies
  this way and drops `recommended_action` and `next_tool_suggestions`.
  Search at `minimal` went from 3,569 to 2,075 characters on this
  repository.
- **Breaking:** `answerability` (the graph-wide health) is returned only by
  `get_minimal_context_tool`; the other Tier 1 tools return it at
  `detail_level="verbose"` (`"full"` for `query_graph_tool`) and never on an
  error. Each reply keeps the `missingness` that limits it, and
  `missing_flows`, `missing_communities`, and `stale_derived_structures`
  appear only on answers that read communities or stored flows; they used to
  fire on every reply of a graph matching HEAD.
- `minimal` and `standard` replies fit one budget each (8K and 32K
  characters). `review_tool(mode="impact")` folds its low-confidence bridges
  into one counted `missingness` item (302K to 6K characters at `minimal`
  here), `mode="context"` caps source at 16K bytes and halves its nested
  graph lists until the reply fits (479K to 32K at `standard`), and
  `query_graph_tool` at `minimal` drops from 16K to 8K.
- `get_minimal_context_tool` searches for the task's words less the routing
  words and the ones that say how to work; it used to search for the whole
  task sentence, which matched nothing.
- The agent workflow (orient, locate, read, trace, judge, confirm, and the
  `next` rule) is written once in `dagayn/skills/workflow.py`; the LLM
  reference, the installed instructions, `AGENTS.md`, `GEMINI.md`, and seven
  skills carry it verbatim, and a test fails when a copy drifts.
- `flow_tool(mode="entry_points")` searches without a hop limit. The limit of
  15 cut 194 of this repository's 5,255 production functions; the longest
  chain is 21 hops and the searches take the same time. The 10,000-caller
  guard stays.
- `untested_change` reaches more of the tests that run the code:
  - a dunder method, property, or validator counts as called wherever its
    class is used;
  - importing a module reaches its module-level instances' implicit methods,
    a package's `__getattr__` / `__dir__`, instances a module-level call
    builds, and calls at the module's top level outside any branch, loop,
    `except` handler, or lambda (marked `import_time` by the parser);
  - a Rust test counts at any number of hops (`test_reach.hop_limit` is
    `null`); other languages keep 4. Rust call chains run deep: among the
    functions a test reached 5-12 hops away, most ran.
  On the test-reach eval, Python untested precision went from 0.42 to 0.86
  at recall 0.69 (from 0.82), and Rust's from 0.12 to 0.39.
- The Python call graph records a function passed as an argument
  (`Thread(target=self._loop)`), listed in a tuple, list, or dict, assigned
  to an attribute, returned, or chosen in a conditional expression as a
  REFERENCES edge; `from m import f as g` then `g()` calls `f` in `m`; and a
  call on a repository module imported anywhere in the file resolves to it.
- The Rust call graph resolves a closure over the elements a call returned
  (`Vec<T>`, `Option<T>`, ...), a method passed as a value
  (`.map(Type::method)`) as a typed REFERENCES, a let-bound closure passed by
  name, and `value.field.method()` inside a macro through the field's type.
  On this repository 119 fewer method calls stay unresolved.
- `review_tool` at `minimal` and `standard` no longer computes the
  score-first summary only `verbose` shows (1.93 s to 1.72 s here).

- The wiki's "Execution Flows" section lists the entry points among a
  community's members instead of the stored flows that pass through it;
  the heading stays for one release so links resolve.
- `review_tool(mode="affected_flows")` answers with `entry_points`: the
  nearest entry points that reach the changed functions (the functions
  whose lines the diff touches), each with one call chain, plus
  `changed_function_count`. The stored flows that contain the change
  (`affected_flows`, `total`) are only in `detail_level="verbose"` for one
  release, listed in `deprecated_fields`.
- `get_minimal_context_tool` no longer returns `top_flows` or
  `flows_affected`: flow names without a file, ranked by a criticality that
  tracks flow size. The explore workflow, skills, MCP prompts, agent
  instructions, and next-step hints point at
  `flow_tool(mode="entry_points")` instead of listing stored flows.
- `flow_tool(mode="list")` no longer returns each flow's `path` and
  `members` node-id arrays or its `files` list (`file_count` stays); on
  this repository the default list went from about 293K to 21K
  characters. `detail_level="minimal"` now names each flow's
  `entry_point`, since many flows share a name such as `main` or `run`.
- `flow_tool(mode="get")` honours `detail_level`: `minimal` drops the id
  arrays and returns the first 50 steps as qualified name and line, with
  `steps_omitted` counting the rest. It used to ignore the argument.

- `refactor_tool` takes `detail_level` (`minimal`, `standard`, `verbose`;
  default `standard`). Below `verbose`, `suggest` states each suggestion
  type's execution plan once in `plans` instead of attaching an
  `execution_plan` and `work_pack` to every suggestion, drops function
  splits' `concern_separation` profile, and keeps `work_packs` for the first
  five (not in `minimal`); on this repository the default 50 suggestions
  went from 221K to 71K characters. A rename preview lists the first 20
  `edits` with `edits_omitted` and per-file `files` counts (585 edits for
  `node_text`: 91K to 8K characters); `verbose` keeps the earlier layout.
- `refactor_tool(mode="suggest")` adds the `complex_hotspot` finding (a
  function past the split thresholds whose lines changed in 5 or more
  commits in the last 90 days) and `undocumented_surface` (a symbol other
  units use most, without documentation). Below `verbose` the reply is the
  findings alone (about 9K characters here, from 71K); the size-based
  `suggestions`, `work_packs`, `guidance`, and `counts_by_type` are only in
  `verbose` for one release, listed in `deprecated_fields`. All three kinds
  are gated in CI at precision and recall 1.00 on the eval.
- `refactor_tool(mode="suggest")` answers with `findings` (and
  `findings_omitted`), a list of refactors worth doing that is empty when
  there is none. The first kind is `unused_symbol`, the verified dead-code
  report without test fixtures; on this repository it is empty, as
  `dead_code` is. `suggestions` no longer include `move` (60 here, almost
  all closures, test helpers, or functions whose callers share their file)
  or `remove` candidates under `fixtures/` or `testdata/` (all 30 here),
  reversing `8adec381`. The refactor eval now gates `unused_symbol` in CI.
- Next-step hints drawn from guidance no longer repeat the same step or
  warning.

### Fixed

- `dagayn tool refactor_tool` with no arguments runs `mode="suggest"`, as
  the MCP tool does, instead of failing with "Input should be a valid
  string" from the rename default.
- `query_graph_tool`'s guidance counts the rows it returns: below
  `detail_level="full"`, `callers_of` folds a node's edges into one row, and
  the count used to be of edges (11 results said to be 13 related nodes).

## 8.0.0 — 2026-10-07

### Changed

- A `DAGAYN_BACKEND` other than unset, empty, or `rust` raises, as
  `python` already did. A value such as `auto` used to select a Python
  graph path that has had no supported use since the engine became
  Rust-only; that path is removed.
- `architecture_analysis_tool(mode="overview")` starts with a map of the
  units the repository declares: Cargo crates, npm packages, Go modules,
  Python import packages, and Terraform modules, found from their manifests
  on disk, with a top-level directory for code no manifest covers. `units`
  lists each with its files, symbols, and tests; `unit_edges` aggregates the
  calls, imports, references, inheritance, and FFI bridges between two
  units, and marks with `declared: true` the pairs a manifest lists, so a
  dependency the graph cannot see (a call inside a macro) still shows.
  `detail_level="standard"` adds each unit's `surface`, the symbols other
  units use most. See `docs/plans/ARCHITECTURE-TOOL-TARGET.md#the-map`.
- The architecture overview answers with `findings`: structural facts worth
  acting on, each naming the place to change, and nothing when there is
  none. `import_cycle` is a set of Python, JavaScript, or TypeScript modules
  that import each other at load time (function-local, `TYPE_CHECKING`, and
  `import type` imports do not count), with the imports to cut;
  `untested_core` is a symbol used from at least the repository's p95 count
  of other files (and at least 5) that no test reaches through its callers
  within 4 hops; `broken_doc_link` is an authored directive pointing inside
  the repository at a file, section, or symbol that does not exist. Each
  kind lists 10 and counts the rest in `findings_omitted`. CI gates each
  kind at precision and recall 0.8 on `eval/run_architecture_eval.py`. See
  `docs/plans/ARCHITECTURE-TOOL-TARGET.md#finding-kinds`.
- The architecture overview's community health report (`communities`,
  `cross_community_coupling`, `warnings`, `architecture_health`,
  `stable_component_policy`, `answerability`) moves behind
  `detail_level="verbose"`, listed in `deprecated_fields`, for one release.
  `minimal` is the map and the findings; `standard` adds each unit's
  `surface`. On this repository `minimal` went from 18,952 to 7,205
  characters. The `hubs`, `bridges`, `knowledge_gaps`,
  `surprising_connections`, and `adp_violations` modes and
  `get_suggested_questions_tool` answer with a `deprecated` note naming
  their replacement, and go after one release.
- `dagayn detect-adp`, `sdp-metrics`, `detect-sdp`, `sap-metrics`, and
  `detect-sap` answer with the matching `architecture_analysis_tool` mode
  instead of a separate Python implementation, so their packages are
  declared units, as over MCP, not directories: on this repository
  `detect-adp` goes from 21 cycles to 0 and `detect-sdp` from 8 violations
  to 0. `--format json` prints the MCP answer without its agent guidance
  (`_hints`, `next_tool_suggestions`, `_runtime`, `_repo`); `sap-metrics`
  lists inapplicable scopes apart in `inapplicable_metrics`, and
  `detect-sap` reports each scope's zone in place of `A` and `I`. The
  `detect-*` commands take `--top-n` and still list everything by default.
  `detect-adp` warns on stderr that it goes with the `adp_violations` mode.
- SDP and SAP metrics, and package-level ADP, are computed over the declared
  units instead of each file's directory; SAP's `scope_kind="directory"`
  keeps the directory scopes. An unresolved import or a standard-library or
  third-party target is no longer matched to a repository symbol by name:
  `import abc` counted as a dependency on a TypeScript namespace `abc` in a
  test fixture. On this repository package-level ADP went from 21 cycles to
  0 and SDP from 8 violations to 0.
- Python and TypeScript imports say whether they run when the module is
  loaded. Python `IMPORTS_FROM` inside a function body carry
  `import_scope: "function"` and inside `if TYPE_CHECKING:` carry
  `import_scope: "type_checking"`; TypeScript `import type` and
  `export type ... from` carry `import_kind: "type"`. The Python extractor
  version is 11 and the JavaScript one 10. See `docs/SCHEMA.md#edges`.
- Rust: the members of an `impl` block in another file than its type now
  belong to the type's node, and the block's `IMPLEMENTS` edges start there
  (#183, #187). The parser can only contain such members in their File node
  and start `IMPLEMENTS` at `file::Type`, which is no node; a
  post-processing step (`foreign_impl_members_linked` in the
  post-processing result) finds the type by name, through the file's
  imports, the module the `impl` names, or the only one in the package's
  source directory. In this repository, `GraphStore` went from 1 `CONTAINS`
  edge to 220. An `impl` for a type parameter or a standard-library or
  dependency type carries `impl_target: "generic"` / `"external"` instead
  and stays as it was. The Rust extractor version is 20. See
  `docs/SCHEMA.md#edges`.
- `review_tool(mode="changes")` answers with `findings`: what a reviewer
  must check before merging that the diff does not show, and nothing when
  the change needs nothing beyond the diff. Each finding is one claim with a
  `kind`, the place to look (`qualified_name` / `file`, or `targets`),
  `evidence` or `sites`, and an `action`. Kinds: `dangling_reference` (a
  removed, renamed, or moved symbol or file still referenced outside the
  change, from a re-parse of each changed file at `base`),
  `unchanged_caller` (a new required parameter or fewer parameters, with
  callers outside the change not edited), `contract_doc_not_updated`,
  `bridge_touched` (a change to where a manifest, Terraform, or FFI bridge
  is defined: a code file's changed functions, never a test file that only
  uses the bridge, and for a TOML manifest only when the table holding the
  bridge's key changed), `untested_change` (one per file, when no test
  reaches the changed code through up to four callers; tests, `build.rs`,
  `examples/`, benches, fixtures, and generated code excluded), and
  `tests_to_run` (one per test file, listing only what the graph marks as
  tests, Rust unit tests one per crate, with a `command`). Comment- and
  layout-only edits are no change (Python is compared by syntax tree, so a
  docstring-only edit is none either). Each kind keeps 10 findings and
  counts the rest in `findings_omitted`; `summary` and `_hints` are built
  from the findings. See `docs/plans/REVIEW-TOOL-TARGET.md`.
- The score-first fields of `review_tool(mode="changes")`
  (`analysis_summary` with `risk_level` and `reason_codes`, `risk_score`,
  `review_priority_score`, `score_semantics`, `review_priorities`,
  `test_gaps`, `test_gap_evidence`, `changed_edges`) appear only at
  `detail_level="verbose"`, listed in `deprecated_fields`. They go after one
  release.
- With no `base`, `review_tool` reviews against `HEAD` while tracked files
  have staged or unstaged edits (the work in progress), and against
  `HEAD~1` on a clean tree. It used to review the previous commit together
  with the work in progress.
- The `review_changes` and `pre_merge_check` MCP prompts leave `base` out
  of their `review_tool` calls when none is given, so they get that
  default instead of always passing `HEAD~1`.
- `dagayn detect-changes`, which the pre-commit hook runs with `--brief`,
  asks `review_tool` instead of the removed Python change analysis:
  `--brief` prints the summary and one line per finding (with the test
  command for `tests_to_run`), the full form prints the `standard` JSON,
  and with no `--base` a dirty tree is reviewed against `HEAD`. It used to
  print a "Review priority score" and review the previous commit together
  with the staged one.
- An explicit `changed_files` list scopes `review_tool` and
  `get_minimal_context_tool`'s risk hint to those files; the base diff no
  longer adds every other changed file's nodes.
- `review_tool(mode="changes")` output is bounded by size, not only by item
  count: flows keep their summary and `changed_steps` (the full steps stay
  in `mode="affected_flows"`), and `minimal` lists the changed files once
  with `change_file_source_counts`. On the repository's last 14 commits,
  `minimal` is 1.8K-14.7K characters (was 5K-27K).
- CI gates each finding kind on a 41-case review eval
  (`eval/run_review_eval.py`, cases in `tests/fixtures/review_eval`): a kind
  below 0.8 precision or recall (`eval/review_thresholds.yaml`) fails the
  build.
- `get_minimal_context_tool` reports changed files as `changes` (`state`,
  `files`, and the count of each `review_tool` finding kind) instead of the
  `risk` level and review-priority score, which ranked identifiers by
  security-keyword prefixes. `key_entities` lists the changed symbols in
  file order instead of by that score.
- Docs, skills, and the installed agent instructions (CLAUDE.md, AGENTS.md,
  and the other platform files) tell agents to read `findings`.
- The Rust front end of `dagayn serve` answers the cases 7.2.0 still left
  to Python's server, so a session no longer starts it for them: jj
  workspaces and SVN working copies (found from the working directory as
  Python finds them, with their freshness, change listings, and diffs, for
  every tool that answered in a git checkout), `get_minimal_context_tool`
  with `changed_files`, any task text, a seeded worktree graph, or an
  unbuilt or drifted graph (it queues the prepare or embedding refresh and
  starts the queue worker itself), `review_tool(mode="changes")` with
  `include_source=true` or `detail_level="verbose"`, review errors (a stale
  jj working copy, a non-UTF-8 git listing, a missing `git` or `svn`, a
  `base` that does not resolve), every `query_graph_tool` case, renames
  with non-ASCII names, `apply_refactor_tool` on missing, unreadable, or
  non-UTF-8 files, `get_wiki_page_tool` for any community name,
  `list_repos_tool` on a missing or malformed registry, and SDP/SAP
  thresholds of any size, with Python's replies. A registry only Python's
  JSON parser reads (`NaN`, lone surrogates) still goes to Python.
- Python's server and the `dagayn` Python CLI answer `review_tool`,
  `get_minimal_context_tool`, `query_graph_tool`, `flow_tool`,
  `architecture_analysis_tool`, `refactor_tool` (rename previews
  included), `apply_refactor_tool`, `get_docs_section_tool`,
  `get_wiki_page_tool`, `list_repos_tool`, `list_graph_stats_tool`,
  `find_large_functions_tool`, and `get_suggested_questions_tool` with the
  Rust implementation the front end uses, after opening the graph as
  before, so `--http`, `python -m dagayn serve`, and `DAGAYN_PYTHON_CLI=1`
  get the same answers. A direct `get_minimal_context` call (`dagayn tool`)
  now carries `_repo`, and a direct `architecture_analysis` call with an
  argument the MCP schema rejects (an unknown `dependency_profile`) raises
  instead of returning a validation envelope.
- Rust extraction takes 44% less time with the same output (#182, #184):
  the five pre-passes share one cursor walk, and the wasm-host, neon, and
  `Deref` passes are skipped when the file lacks the literal they look for.
  Over 20,000 crates.io files it takes 38.0 s instead of 68.7 s, with
  byte-identical nodes and edges.
- tree-sitter goes to 0.27 and 13 grammar pins to their latest upstream
  revisions (#185): C, C++, C#, Dart, Elixir, GDScript, Kotlin, PHP, R,
  Scala, and Vue to their default branch, Perl to its 2.x release branch,
  and Swift to 0.7.4 from the grammar's own generated-files branch instead
  of the tree-sitter-language-pack sdist. Over 26,430 files in those
  languages, output changes in 110, mostly recovered declarations (Kotlin
  and PHP classes lost to error recovery, Swift nested types qualified under
  their parent, Scala names read correctly); C headers holding C++ code
  recover differently in 45 of 11,835. One C# file became a whole-file
  ERROR with the new grammar, which a local grammar patch fixes (see
  Fixed). Extractor versions: JavaScript 9 (Vue), C / C++ / Objective-C 7,
  C# 6, Kotlin 5, Dart 5, Swift 4, Perl 4, Scala 4, Elixir 3, R 3,
  GDScript 3, PHP 3, so `dagayn update` re-parses those files.
- The Python extractor (`.py`, Jupyter notebooks, marimo apps, Databricks
  exports) parses with Ruff's parser (`ruff_python_parser` 0.0.16) instead
  of the tree-sitter Python grammar (#181). Python extraction runs about
  5.8 times faster (site-packages, 6,609 files: 7.2 s to 1.2 s) and
  recovers more definitions and calls from files with syntax errors. The
  graph output is the same except for these improvements: a definition's
  `line_end` no longer counts the comment lines after its last statement;
  receivers typed through a union annotation (`x: dict[str, int] | None`)
  resolve their member calls; calls inside `[*f()]` displays and through a
  parenthesized callee are found; string arguments are read decoded, with
  implicit concatenation joined (bridge targets, notebook SQL table
  imports); an interpolated f-string is a dynamic bridge target;
  `type X[T] = ...` is named `X`; a parenthesized return annotation loses
  its parentheses. The Python extractor version is 10, so `dagayn update`
  re-parses Python files. See `docs/plans/RUFF-PYTHON-PARSER.md`.
- The Rust workspace targets 1.98.0 (Ruff's parser crates need 1.97).
- Grammars can carry local patches (#186):
  `vendor/grammar-patches/<language>/` holds the patches, and `vendor/grammars/<language>/` the parser generated
  from them, which builds copy over the pinned upstream source (no
  tree-sitter CLI or node needed). `tools/regenerate_patched_grammars.py`
  regenerates it with the CLI version upstream generated with, after
  checking that version reproduces upstream's `parser.c`. Rust takes three
  unmerged upstream fixes (tree-sitter-rust#317 `~` in macro token trees,
  #271 `where` on unit structs, #281 `pub type` in extern blocks); on
  20,000 crates.io files, files with a parse error went from 101 to 80 and
  the graph output did not change. The Rust extractor version is 19.
- A grammar source staged under `dagayn/_vendor_grammars/` records the pin
  (and patches) it came from, and the build replaces one staged from an
  older pin instead of compiling it.

### Added

- Each tree-sitter grammar is a Cargo feature, `lang-<language>`
  (`lang-rust`, `lang-go`, `lang-markdown`, ...), and `all-languages`, the
  default, turns on all of them, so default builds and the published wheels
  are unchanged. `dagayn-parser`, `dagayn-build`, `dagayn-cli`, and
  `dagayn-py` forward the `lang-*` features; build with
  `--no-default-features --features lang-...` to compile only some
  grammars. A file of a disabled language gets its File node and no
  symbols. A clean release build of `dagayn-parser` takes 16 s wall / 31 s
  CPU with no grammar instead of 20 s / 74 s. See
  `docs/GRAMMAR-PROVISIONING.md#building-a-subset-of-grammars`.

### Removed

- The tree-sitter Python grammar: `dagayn-grammars` no longer compiles it,
  `dagayn.vendor_grammars` no longer fetches it, and the `lang-python` Cargo
  feature is gone from every crate. Python needs no grammar, so every build,
  including `--no-default-features`, parses Python and notebooks.
- The tree-sitter PowerShell grammar (about 1 MB of compiled tables in
  `dagayn._core`). PowerShell files were parsed only to be given a File
  node; they get the same File node without the parse.
- The Python change analysis nothing called any more: `dagayn.changes`
  (`analyze_changes`, `parse_git_diff`, `compute_risk_score`, ...),
  `dagayn.coverage`, `dagayn.constants`, and the `_core.GraphStore`
  bindings only they used. `review_tool` (Rust) is the change analysis.
- The Python bodies of the tools Rust now answers: `dagayn.tools.review`,
  `review_context`, `review_flows`, `review_helpers`, `flows_tools`,
  `community_tools`, `architecture_tools`, `sap_tools`,
  `query_graph_dispatch`, and `node_source`, `dagayn.bare_name_resolution`,
  `dagayn.refactor.apply`, `dagayn.refactor.rename`,
  `dagayn.wiki.get_wiki_page`, `dagayn.stability_policy`, and the Python
  architecture analyses (`find_hub_nodes`, `find_knowledge_gaps`,
  `find_surprising_connections`, `generate_suggested_questions`,
  `communities.get_architecture_overview`). Call the tool functions
  (`review_func`, `query_graph`, `refactor_func`, ...) instead.
- Compatibility layers, now that nothing in the package needs them:
  the `dagayn.incremental` re-export module (import from
  `dagayn.incremental_build`, `dagayn.incremental_files`,
  `dagayn.incremental_update_pipeline`, or `dagayn.paths`), the function
  re-exports of the `dagayn.tools` package (import from the tool's own
  module, e.g. `dagayn.tools.query`), `dagayn.parser.types` and
  `dagayn.parser.test_detection` (use `dagayn.parser._base`), and
  `dagayn.migrations` (the schema version lives in `dagayn-graph`).
- Modules nothing reached: `dagayn.enrich` (its CLI subcommand was already
  gone), `dagayn.eval.token_benchmark`, and `dagayn.graph._edge_records`.
- Python functions only tests called, most of them the Python halves of
  work the Rust core now does: Markdown artifact resolution and its typed
  result models, namespace visibility for bare-name resolution, the
  git/svn file listing and the per-file worker parse of the old Python
  build, and small helpers (`projection_for_detail_level`,
  `embedding_needs_refresh`, `active_tool_surface`, and others).
- `dagayn install` and `dagayn init` no longer accept the legacy `--mode`
  names `fts`, `local`, `llama-qwen3`, and `remote`, the no-op `--skills`,
  `--hooks`, and `--all` flags, or `--local-embedding` (pick the sidecar
  with `--mode local-embedding` or `--mode local-embedding-llama`; the
  `--local-embedding-port` / `-bin` / `-timeout` flags stay).

### Fixed

- Rust: a function is a test by a test attribute (`#[test]`,
  `#[tokio::test]`, ...) or a `tests/` path, not by a name starting with
  `test`. Helpers such as `test_node_json` and `tests_to_run` were Test
  nodes (25 in this repository), and their calls became `TESTED_BY` edges
  that made the functions they call look tested. Other languages keep the
  name rule. The Rust extractor version is 18.
- `review_tool(mode="changes")` never noticed a graph whose line ranges were
  stale: it looked up the file hash under the absolute path the review
  passes, while the graph stores repository-relative paths, so a function
  prepended before re-indexing moved every diff hunk onto the wrong
  function. A stale file now maps all its functions and is reported in
  `stale_graph_line_ranges` at every detail level, and `changed_functions`
  drops functions the base comparison shows unchanged but for comments or
  layout.
- `review_tool` hints list each next step once; several untested files used
  to repeat the same hint.
- `refactor_tool(mode="dead_code")` counts candidates under `fixtures/` or
  `testdata/` in `suppressed` as `test_fixture` instead of listing them: on
  this repository it went from 31 symbols, 30 of them sample functions
  written to be parsed, to 0. `mode="suggest"` still ranks them last.
- `query_graph_tool(pattern="callers_of")` answered in Rust skips every
  builtin call name Python skips (167, such as `then` and `log`); it used to
  skip only 32 array methods and walk the graph for the rest.
- C#: a binary operand compiled conditionally, operator included
  (`x != null\n#if X\n&& y\n#endif`), made the whole file an ERROR with
  tree-sitter-c-sharp 8c0abe0, losing every class in it; a local grammar
  patch parses it, and initializer elements inside `#if`, as code. The C#
  extractor version is 7.
- A Python-side SQLite connection to the graph could delete the WAL files
  under the native store in the same process, after which every native
  connection failed with "disk I/O error". The cache check on every tool
  call (`_data_version`), the answerability queries, and the corruption
  probe now open the graph read-only, and the connections that write
  (`borrowed_sqlite_connection`, `EmbeddingStore`, the registry pool) keep
  the WAL on close (`SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`); the native store
  checkpoints on its own.
- Two tool calls reading one cached graph at the same time could let a
  writer in while one was still reading: each lookup wrapped the store's
  `close()` again, so the first reader to close released both readers'
  shared locks. The store is wrapped once.
- The ADP/SDP/SAP architecture tools (`detect_adp_violations_func`,
  `compute_sdp_metrics_func`, `detect_sdp_violations_func`,
  `compute_sap_metrics_func`, `detect_sap_violations_func`) and
  `get_wiki_page_tool` never closed the graph they opened, so each call left
  its store lease and the shared read lock held, and a later writer in the
  same server waited on it.
- Build results (the MCP build tool, `session prepare`, the queue worker)
  reported `warnings: []` whatever the build had warned about: the
  post-processing result's empty list replaced the build's. The two lists
  are now joined, the build's first.
- `dagayn install --mode remote-embedding` now prints the environment
  variables the chosen provider needs: the check compared the mode against
  the legacy `remote` name, which was normalized away first, so it never
  ran.

## 7.2.0 — 2026-10-05

### Changed

- The Rust front end of `dagayn serve` now speaks the 2026-07-28 MCP
  protocol that Claude Code uses: it answers `server/discover`, the
  listings, and the natively answered tools in that envelope. Before, every
  request of a 2026-07-28 connection went to Python, so in Claude Code none
  of the tools answered in Rust and every session started Python's server.
  A session of `server/discover`, the listings, and eight tool calls is now
  answered without starting it. The Python server now reports dagayn's
  version in `serverInfo` instead of fastmcp's, as the front end does.
- The Rust front end now answers argument errors itself instead of
  starting Python's server for them: an unknown `query_graph_tool` pattern
  or a depth it does not apply, a `semantic_search_nodes_tool` limit below
  1, a `flow_tool` `get` or `architecture_analysis_tool` `community`
  without a selector, a `refactor_tool` rename with a missing or empty
  name, and any `get_docs_section_tool` `max_chars`, all with Python's
  replies.
- With `CRG_DATA_DIR` set, the Rust front end of `dagayn serve` now finds
  a checkout's graph in its `<CRG_DATA_DIR>/<name>-<digest>` subdirectory,
  as Python does, and answers from it instead of leaving every call to
  Python. A graph Python would still have to create or move there (a
  shared `graph.db` from before the subdirectories, a legacy slug) is left
  to Python as before.
- A tool call that reaches the Rust front end while the graph is being
  written (an edit's queued update holds the lock for one to two seconds)
  now waits for the writer, up to `DAGAYN_READ_LOCK_TIMEOUT` capped at 3 s,
  and is answered in Rust. Before, it started Python's server for the rest
  of the session. A graph still busy after that goes to Python as before.
- The Rust front end of `dagayn serve` now answers tool calls that omit
  `repo_root` on a server started without `--repo`, which is how the
  installed MCP entries run. It resolves the root the way Python's
  `find_project_root` does (`CRG_REPO_ROOT`, the working directory's git
  checkout, then `CLAUDE_PROJECT_DIR` / `CURSOR_PROJECT_DIR` /
  `WORKSPACE_FOLDER_PATHS`) and reports `_repo.source: "auto"` as Python
  does. Before, every such call fell back to Python, so the natively
  answered tools never ran in Rust in a real session. A session of a
  minimal context and two queries now takes 0.25 s and 66 MB instead of
  0.77 s and 225 MB here. jj and SVN checkouts, ambiguous workspace hints,
  and an auto-detected home directory or filesystem root are still left to
  Python, which explains them.
- `dagayn serve` over stdio (from the `dagayn` command) answers
  `initialize`, `ping`, and the tool, prompt, and resource listings from a
  Rust front end (and, from the replies recorded with that surface,
  `prompts/get` for every prompt) and loads fastmcp and the tools only for
  the first call,
  which it then relays to them unchanged. `initialize` returns in 0.15 s
  instead of 0.50 s here, and a session that only lists stays at 66 MB
  instead of 150 MB; a session that calls a tool ends up where it was.
  `--http`, `python -m dagayn serve`, and `DAGAYN_PYTHON_CLI=1` keep
  fastmcp's own stdio loop. `list_graph_stats_tool` and
  `get_docs_section_tool` are answered in Rust as well when the repository
  is given or pinned and its graph is ready, so a session that only uses
  them never starts Python's server. `get_minimal_context_tool`, the first
  call of a session, is answered in Rust too when the graph is at HEAD and
  nothing needs to be queued: from starting the server to its result takes
  0.17 s and 71 MB instead of 0.65 s and 219 MB here. `query_graph_tool`
  `callers_of` / `callees_of` on an exactly named node is answered in Rust
  as well (about 33 ms instead of 68 ms per call here), so a session of a
  minimal context and such queries stays at 71 MB instead of 215 MB.
  `source_of`, targets given by name, and `callers_of` through the
  bare-name fallback are answered in Rust as well (as is every other
  `query_graph_tool` pattern, `tests_for` included, at any depth and
  detail level), and so is
  `semantic_search_nodes_tool`, both on a graph without embeddings when no
  embedding provider is configured and, with the vectors of a localhost
  OpenAI-compatible sidecar (`dagayn serve --local-embedding`, or the
  provider a graph's stored identity names), embedding the query over HTTP
  and ranking it with the same native scan (a session's first search here
  takes 0.31 s instead of 0.88 s, a later one 0.08 s instead of 0.13 s), and
  `review_tool`
  `mode="changes"` (`standard` and `minimal`), `mode="context"`,
  `mode="affected_flows"`, and `mode="impact"` in a git checkout,
  `flow_tool`, every `architecture_analysis_tool` mode, and every
  `refactor_tool` mode and `apply_refactor_tool` (a preview either side
  makes is applied by either side, and a dry run's diff is Python
  `difflib`'s byte for byte), and `ensure_graph_tool` when the graph
  is already ready (building, updating, seeding, and embedding stay
  Python's); on the full surface (`--tools all`), `find_large_functions_tool`,
  `get_suggested_questions_tool`, `get_wiki_page_tool`, `list_repos_tool`,
  and `traverse_graph_tool` (its start node through the same embedding arm
  as `semantic_search_nodes_tool`) are answered in Rust too, and so is
  `run_postprocess_tool` until the session first needs Python's server
  (1.15 s instead of 1.54 s on a 15k-node graph); a `changes` review takes 2.0 s and
  410 MB instead of 9.8 s and 772 MB here.
- The installed `dagayn` command now runs `build`, `update`, and `status` in
  the Rust CLI, compiled into `dagayn._core` (no second binary in the
  wheel). Every other command, `--help`, `--version`, and any flag or
  situation the Rust CLI does not handle yet (see below) still runs the
  Python CLI, decided before the graph is touched. Hooks that call
  `dagayn update` or `dagayn status` directly (the plugin hooks, commit-time
  checks, `post-commit`, Cursor, opencode) stop loading the Python CLI: a
  warm hook update with nothing to do takes 0.11 s and 108 MB instead of
  0.33 s and 190 MB here. `dagayn queue add update|postprocess|prepare
  --repo ...`, what the installed Claude Code, Codex, Cursor, and opencode
  edit hooks run, also skips the Python CLI and calls the task queue
  directly: 0.02 s and 28 MB per edit instead of 0.17 s and 71 MB.
  `DAGAYN_PYTHON_CLI=1` keeps everything in Python, and `python -m dagayn`
  always runs Python.

- Bare-name resolution loads the node tables, import targets, and declared
  function names once per run instead of once per pass, and reconciles
  `TESTED_BY` starting from the test nodes. An update after one edit here
  takes 1.09 s instead of 1.20 s; the stored graph is unchanged, edge ids
  included.
- Manifest bridge extraction (maturin, setuptools-rust, Cargo, wasm, OpenAPI
  clients, CMake, meson, node-gyp, Zig, Makefiles) runs in Rust. Two visible
  differences: generated-client consumer edges come in sorted order instead
  of hash-seed order, and `.dagaynignore` is matched by the same globset
  rules that already choose which files to parse (`{a,b}` alternation works,
  `**/x` also matches `x` at the root).

### Added

- A Rust `dagayn` CLI (`crates/dagayn-cli`) with `build`, `update`, and `status`, every command the
  generated hooks call. `status` prints what the Python one prints in each
  sync state. `build` and `update` write the same graph, metadata,
  and post-processing results as the Python CLI, which CI checks on every
  snapshot fixture (`update` through three rounds of edits, deletions, and
  renames), and take the same lock. `update` keeps the hook behaviour:
  `DAGAYN_HOOK_UPDATE` skips instead of waiting for a writer, honours
  `.dagayn/hook-skip`, and stops after `--budget-seconds` (120 s for hooks).
  A warm hook update with nothing to do takes 0.09 s instead of 0.32 s here,
  and `status` 0.07 s instead of 0.28 s.
  `--scip`, embeddings, jj and SVN working copies, `CRG_DATA_DIR`, a legacy
  `.dagayn.db`, seeding a new worktree's graph, a run without `--repo`
  outside a plain git checkout or with `CRG_REPO_ROOT` or an editor workspace
  variable set, and a corrupt graph go to the Python CLI for now.
- The MCP snapshots also freeze each fixture's graph (`graph.json`) and
  metadata, and cover manifest bridges with two more fixtures.
- MCP response snapshots (`tools/mcp_snapshot.py`,
  `tests/test_mcp_snapshots.py`): each parity fixture is built with the CLI
  and queried through `dagayn serve` over stdio, and 88 read-only tool
  responses plus the tool and prompt listing must match committed
  snapshots. The harness does not import the server, so
  `DAGAYN_CLI_CMD` / `DAGAYN_MCP_SERVER_CMD` can point it at another
  implementation.

### Fixed

- `get_docs_section_tool` answered an unknown section with a fixed list
  of section names that had gone stale: it omitted `trust` and would have
  kept naming removed sections. It now lists the sections the reference
  file actually holds.
- `refactor_tool(mode="dead_code")` (and the `remove` suggestions of
  `mode="suggest"`) no longer calls a symbol dead while the repository may
  still use it. A graph candidate (no callers, tests, importers, references,
  or subclasses) is now reported only if it is not an FFI export, registered
  by a decorator or a Rust attribute, a method of a class with a base or an
  interface, a trait method, or a module, and its name appears nowhere in
  the repository's files (tracked and untracked, Markdown and config
  included) outside its own definition. The rest are counted in a new
  `suppressed` field by reason, `verification` says how many files were
  searched, and the summary says how many were left out. On this repository
  the list went from 482 candidates, most of them used through callbacks,
  type annotations, re-exports, string registries, decorators, and trait
  dispatch, to 33 symbols nothing refers to. When the sources cannot be read
  nothing is claimed. The Python `find_dead_code` now runs the same Rust
  analysis as the native tool. Every language gets the same care: annotations
  and attributes read from the source (`@GetMapping`, `[HttpGet]`,
  `#[Route]`, `@objc`, `@impl`; doc-comment tags such as `@param` are not
  annotations), `override`/`@Override`/`operator` markers, methods a runtime
  calls by protocol (`toString`/`equals`, `Dispose`, Go's `init` and
  `String`/`Error`, Ruby's `to_s`/`initialize`, PHP and Lua `__` methods,
  Godot `_ready`, GenServer callbacks, ...), interface, protocol, and
  abstract members, and methods of classes a framework annotation registers.
- `architecture_analysis_tool(mode="adp_violations")` returns the same
  partial list in every process once a graph has more than 5000 cycles
  (#179). `networkx.simple_cycles` met cycles in hash order, so which 5000
  were kept changed per process; the cycles now come from one Rust walk
  (`_core.bounded_simple_cycles`) that goes in node-name order and is shared
  with the native tool, which therefore answers truncated lists too.
- An incremental update stores the same change the same way every time, and
  `dagayn update` with the Rust CLI and with `DAGAYN_PYTHON_CLI=1` now leave
  identical graphs. Python walked the changed and dependent files in a set's
  hash order (so the new nodes' ids, and the flows that list them, depended
  on the process), and the incremental flow trace read each function's
  callees in a hash-set-chunked order and traced new entry points in hash
  order, so a flow capped at its 512-node budget kept different nodes from
  one run to the next. Dependents keep their hop-then-path order, callees
  are read in edge-id order as a full rebuild reads them, and entry points
  are traced sorted.
- Community detection gives the same communities for the same graph. Splitting
  an oversized community re-ran Leiden over its members in a hash set's order,
  so the parts (their number, members, and `-subN` names) changed from run to
  run, even within one process; a tie for the dominant language was broken
  the same way. Members are now visited in sorted order and ties go to the
  smallest language name.
- Semantic search reported a different `embedding_health` on the first call
  in a server process than on later ones when the embedding provider leaves
  the dimension unpinned (as the `dagayn serve --local-embedding` sidecar
  does): the first call named the provider without `#dim=` and added
  `dimension_source: "stored_vectors"`, later calls on the cached store
  named it with the stored dimension. The stored dimension is now adopted
  before the health record is built, so every call reports the latter.
  `dimension_source` still marks a partition stored without `#dim=`.
- `review_tool` `mode="changes"` lists each changed node's edges in the same
  order from one server process to the next; past 225 endpoints they used
  to move around.
- `review_tool` `mode="impact"` and `mode="changes"` no longer reorder
  changed nodes and low-confidence bridge caveats from one server process
  to the next when a change touches many nodes.
- A `dagayn serve` session (fastmcp's loop) could lose its graph for the
  rest of the session: a semantic search with no embedding provider opened
  an `EmbeddingStore` anyway, which created the embeddings schema and kept a
  writable connection cached, and once the native graph store closed, every
  later SQLite connection in the process failed with "disk I/O error" (the
  two SQLite libraries in one process cannot see each other's locks). Search
  now opens no store without a provider, and the Rust tools open graphs
  read-only.
- The Rust `dagayn build` and `update` now create the embeddings tables and
  triggers the Python build creates. The parity snapshots record every
  table, index, and trigger, so a schema difference between the backends
  fails them.
- `list_graph_stats_tool` no longer writes to the graph: counting vectors
  created the embeddings table, after which `dagayn status` reported
  embeddings as "empty" instead of "not indexed".
- `prompts/get` failed for all five MCP prompts with "messages[0] must be
  Message or str" under fastmcp 4: the prompts returned plain dicts. They
  return their message texts now, and `protocol.json` in the MCP snapshots
  freezes each rendered prompt.
- Native binding edges (`CROSS_ARTIFACT` from `native_bindings`) were
  stored in hash-map order, so the same graph got different edge ids on
  every build. They are now stored sorted.
- A corrupt `graph.db` is quarantined again when the native store is the one
  that finds it. The CLI only caught `sqlite3.DatabaseError`, so the native
  store's `RuntimeError` escaped as a traceback on every hook run.
- The same graph now gets the same results on every build. Community ids
  and names, flow ids and the order of flows with equal criticality, the
  member order of reported dependency cycles, and the edge list of
  `review_tool(mode="changes")` depended on hash-map iteration order.
- Edit-hook updates no longer redo post-processing on an unchanged graph.
  Manifest bridge discovery honored `.dagaynignore` but not `.gitignore`, so
  it stored nodes for gitignored manifests and for gitignored files a tracked
  manifest points at; the next `dagayn update` pruned them as out of scope
  and its post-processing stored them again. Each hook
  run rebuilt FTS, centrality, and bare-name edges: 1.7 s and 389 MB on this
  repository, now 0.34 s.
- `get_minimal_context` assesses graph sync once per call and derives the
  freshness reason codes from it, instead of running the same `git` commands
  up to three times (MCP path: 148 ms to 80 ms on this repository).

### Removed

- The unused `igraph` dependency. Community detection has been in Rust since
  the core migration.

## 7.1.1 — 2026-10-02

### Fixed

- `dagayn install` refreshes instruction sections whose text is out of date
  (`~/.claude/CLAUDE.md`, `AGENTS.md`, ...). It used to treat any existing
  dagayn section as current and skip it, so an upgrade kept the old guidance.
  The preview labels such files `(update)`.
- Agent context is smaller and repeats itself less. The installed
  instruction section (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, ...) drops
  from about 7.6 KB to 4.8 KB: one workflow, one table of the nine default
  tools (now including `get_docs_section_tool`), tool-neutral wording instead
  of "Grep/Glob/Read", and a short Markdown directive policy that points at
  the `writing-markdown-document` skill. Only review-changes,
  explore-codebase, and debug-issue repeat the trust tiers; the other skills
  point at them. Skills other than semantic-search and build-graph get a
  two-line install search note instead of the full one, and skill
  descriptions are about 30% shorter with clearer hand-offs (review-pr owns
  PRs and other authors' branches, build-graph defers to worktree-sync,
  semantic-search only when the name is unknown).
- The Claude Code SessionStart hook says "not a git repo" only when there is
  no repository; a failed `session prepare` now reports itself. Its output is
  the summary line plus where to start, without the repeated `Sync:` and
  `Phases:` lines. The Cursor hook keeps stderr logs out of the agent's
  `additional_context`.
- The MCP server `instructions` describe dagayn (code, Markdown, and
  Terraform in one graph), the `get_minimal_context_tool` entry point, the
  review and trace tools, and the `source_of` / trust rule, instead of the
  upstream one-line summary. Clients that never ran `dagayn install` get
  them too.
- `review_tool`, `flow_tool`, and `architecture_analysis_tool` describe their
  modes and non-obvious parameters (`base` and the merge base, `flow_id` /
  `flow_name`, `min_delta`, `min_distance`, `dependency_profile`, ...).
  `semantic_search_nodes_tool` lists the `DocSection` / `DocBody` kinds.
  Implementation notes (`asyncio.to_thread`, issue numbers) move out of tool
  descriptions into code comments, and the default descriptions shrink to
  about 7 KB in total.
- The `pre_merge_check` MCP prompt told agents to call
  `refactor_tool(mode="dead_code", detail_level=...)`, which the tool rejects,
  and neither review prompt passed its `base` argument to `review_tool`; both
  now do. A test checks every call a prompt spells out against the tool
  signature. The prompt preamble drops the "at most 3 tool calls" rule and
  adds the `source_of` confirmation step.
- `refactor_tool` defaults to `mode="suggest"`; the old `rename` default
  failed without `old_name` / `new_name`.
- Hint `next_steps` keep the whole action (`review_tool mode="impact" --
  ...`) instead of only the text after `--`, which lost the mode.
  `get_minimal_context_tool` no longer repeats `next_tool_suggestions` as
  `_hints`, and its `graph_health` keeps `reason_codes`.
- The trust ranking no longer calls every `evidence_type=authored` result
  Highest: every Markdown result carries that label, so only
  `implemented_by` / `implements_contract` links whose target exists rank
  there. Skills stop saying `degraded` means missing flows (`status` stays
  `ok` with `missing_flows`; read `reason_codes`), review-changes uses the
  merge base, review-pr drops an unneeded `force=True`, and the
  semantic-search table lists the real `dagayn install --mode` names.
- Skills, the installed agent instructions (`CLAUDE.md`, `AGENTS.md`, ...),
  and the MCP tool descriptions share one trust ranking (Highest / Medium /
  Low), with the full rules in `get_docs_section_tool(section_name="trust")`.
  The earlier wording keyed freshness on orientation codes that
  `get_minimal_context_tool` does not return (it now uses `sync.state`),
  ranked every non-SCIP call edge as Low regardless of its tier, and cited a
  `resolved_by` field on import edges that does not exist. The default tool
  descriptions shrink back to one trust line each.
- `callers_of` on a package name (`subprocess`, `std`, `builtins`,
  `net/http`) lists the callers of that package, as
  `docs/CALL-RESOLUTION.md` promises; it used to search for a symbol of that
  name and answer `ambiguous`. A repository symbol of the same name still
  wins.
- A `dagayn:` directive shown inside a Markdown code span or fenced block is an
  example and creates no edge (guides and README translations had created
  `HIGH` links to `path::symbol`). Markdown files re-parse once on the next
  update.
- A `dagayn:` directive or a Markdown dependency comment naming a section or
  symbol that its indexed file does not have (a renamed symbol, a heading
  typo) is demoted to `LOW` after Markdown reference resolution, so
  `implementations_of` no longer reports it as an authored contract; the tier
  comes back once the target exists. Targets in files the graph does not
  index, and edges to things that are never nodes (commands, files a program
  writes, Terraform providers), keep their tiers.
- `cross_repo_search_tool` applies `limit` per repository, as documented; the
  merged list was cut to `limit` overall, so one repository's higher score
  scale could hide every hit from the others.
- `dagayn install` says Cursor worktrees run `dagayn session prepare`, which is
  what it writes to `.cursor/worktrees.json`.

- `dagayn install` writes dagayn's Claude Code skills to `~/.claude/skills`
  only and removes the copies earlier installs put in `<repo>/.claude/skills`:
  Claude Code loads both, so every skill was listed twice. Copies committed to
  git are the team's and stay. The repository copy is written only when the
  home directory is not writable.
- `dagayn install` now writes Claude Code skills as `<name>/SKILL.md`
  directories, the layout Claude Code loads. Earlier versions wrote flat
  `~/.claude/skills/<name>.md` files that Claude Code never loaded, so the
  dagayn skills were invisible there; an upgrade removes those files and the
  retired `wiki-research` skill, keeping any skill that is not dagayn's.
- The packaged skills match the current tools: review skills read the flat
  `detail_level="minimal"` fields (`analysis_summary` exists only at
  `standard`), `apply_refactor_tool` is described as same-session only, graph
  freshness uses `sync.state`, `ensure_graph_tool` bootstraps are noted to
  lack flows and communities until `dagayn postprocess`, search guidance reads
  `embedding_health.requested_text_mode` instead of the never-returned
  `rerank_intent`, and `dagayn build --scip`, `depth`, and `importers_of`
  section widening are covered. Example `dagayn:` directives in the skills no
  longer create real edges, and every skill description now says when to use
  it.

## 7.1.0 — 2026-10-01

### Added

- `dagayn build --scip` settles call targets with the SCIP indexers found on
  the machine (`rust-analyzer scip` for a Cargo workspace, `scip-typescript`
  for each `tsconfig.json` with installed `node_modules`) before
  post-processing. Each `CALLS` edge is matched to the index's reference at
  its called name and moved to the definition's node or the symbol's
  package (`resolved_by: "scip"`, `HIGH`); unresolved calls of a closure or
  a callback record `callee_local`. On this
  repository's v7.0.0 sources, unresolved calls drop from 2,597 to 1,126
  (Rust 1,167 → 14, TypeScript 483 → 194) in a 15 s build.
- `build --scip` also runs scip-go, scip-python, scip-java (Java/Kotlin,
  only with `DAGAYN_SCIP_ALLOW_BUILD=1`, since it runs the project's build),
  scip-clang, scip-dotnet, scip-ruby, scip-dart, scip-php, and scip-r for the
  projects that need them. Their answers fill: what the extractor resolved
  is kept. A project whose indexer is missing gets a `hint:` with the install
  command and keeps dagayn's own resolution. With scip-python, this
  repository's v7.0.0 sources drop to 926 unresolved calls.

- A method on the result of a Python standard-library call of known return
  type points at that type's package: `conn.execute(..).fetchall()` is
  `CALLS -> sqlite3` (`external_symbol` `sqlite3.Cursor.fetchall`),
  `re.match(..).group()` `re`, `hashlib.sha256(..).hexdigest()` `hashlib`,
  `parser.add_subparsers().add_parser(..)` `argparse`, `path.open().close()`
  `io`. A method on what any other package call returned stays to later
  passes (`path.read_text().splitlines()` is `builtins`').
- The same for JavaScript and TypeScript packages:
  `vscode.window.createOutputChannel(..).appendLine(..)` is `CALLS ->
  vscode` (`vscode.OutputChannel.appendLine`),
  `workspace.getConfiguration(..).get(..)` `vscode`,
  `d3.select(..).append(..).attr(..)` `d3` down the chain, and
  `spawn(..).on(..)` `node:child_process`. Calls typed by either table
  carry `inferred_from: "return_table"`.
- More Rust methods only the standard library defines point at `std` on an
  untyped receiver: `cmp`, `partial_cmp`, `total_cmp`, `then_with`,
  `as_ptr`, `to_ascii_lowercase`, `is_ascii_digit`, `trim_end_matches`,
  `round`, `clamp`, `get_unchecked`, and others.

### Fixed

- A call on the result of a call that observed-method inference typed
  (`conn.prepare(..)?.query_map(..)` with an untyped `conn`) now follows
  it: return-type resolution runs once more after that inference.
- Calls a return table typed no longer teach observed-method inference:
  `config.get(..)` on a `vscode.WorkspaceConfiguration` would otherwise
  have taken every untyped `map.get(key)` for `vscode`'s. Only types the
  code writes count as observations.

- A Rust method on a cell or lock guard (`self.bindings.borrow().snapshot()`,
  `state.lock().unwrap().save()`) no longer points at `std`: the guard
  derefs to its contents. On this repository 215 such calls had been
  `std`'s.
- A member call on a receiver of unknown type no longer binds to a method of
  a class enclosing the caller (`this.item.dispose()` inside `StatusBar` was
  `StatusBar.dispose`).
- Python `super().m()` binds to the base class's `m`
  (`super().__init__(name)` in `AuthService(BaseService)` was
  `AuthService.__init__` itself), and a call on an imported module
  (`query_module.get_impact_radius()`) no longer binds to a same-named
  method of the file. Python and Go graphs re-parse once on the next
  update.

On this repository's v7.0.0 sources, calls left unresolved (`LOW`) went
from 3,070 to 2,597; the last fixes turn about 230 wrong targets into
unresolved ones, which a [SCIP comparison](docs/plans/SCIP-CALL-RESOLUTION.md)
found.

## 7.0.0 — 2026-10-01

### Added

- Calls and imports into a language's standard library point at its
  package, in every language: `subprocess.run(...)` is `CALLS ->
  subprocess`, `len(x)` `CALLS -> builtins`, `Vec::new()` / `format!` /
  `Some(x)` `CALLS -> std`, `fmt.Println` `CALLS -> fmt`,
  `System.out.println` `CALLS -> java.lang`, `Console.WriteLine` `CALLS ->
  System`, `fs.readFile` `CALLS -> node:fs`, `console.log` `CALLS ->
  globalThis`, `printf` `CALLS -> libc`, `std::sort` `CALLS -> std`,
  `Enum.map` `CALLS -> Enum`, and so on for Kotlin, Scala, Objective-C,
  PHP, Ruby, Perl, R, Julia, Dart, Swift, GDScript, Lua, Zig, and Bash.
  `use std::collections::{HashMap, HashSet}` is one `IMPORTS_FROM -> std`
  with the imported `paths`. The edges carry `external: true`, `stdlib:
  true`, `external_package`, and `external_symbol` with the name they
  resolve to (`subprocess.run`, `pathlib.Path.read_text`, `Vec::new`), so
  `callers_of("subprocess")` lists them. They are `HIGH` when named through
  the standard library (an import of it, a path rooted at it) and `MEDIUM`
  when inferred from a builtin name alone or from a variable's binding, and
  post-processing no longer demotes them to `LOW` for having no node.
  Before, they were bare names mixed in with the calls resolution missed,
  and bound by name to this repository: `subprocess.run(...)` to a local
  `def run`, `Path(p).read_bytes()` to a local `read_bytes`,
  `parts.join("/")` on a `Vec` to a local `fn join`. They make no
  TESTED_BY. A Go package of the repository's own module (`go.mod`) is
  never the standard library, even under a root like `crypto/`.
- Calls and imports into third-party packages are `external` with the
  package as the target too: Rust crates the package's `Cargo.toml` depends
  on (`serde_json::to_string`, `node.kind()` with `use tree_sitter::Node`;
  workspace crates stay in the repository), and Python modules that are
  neither the standard library nor the repository's (`yaml.safe_load`,
  `from pytest import raises`). Rust and JavaScript / TypeScript external
  edges are `HIGH` (named through an import of the package), Python ones
  `MEDIUM` (the module may be the repository's under a layout the resolver
  misses). Post-processing keeps the tier of any external edge its
  extractor gave one.
- Every language with member calls types their receivers the same way:
  JavaScript / TypeScript, Java, Kotlin, Scala, C#, Go, Swift, Dart, C++,
  Objective-C, PHP, Ruby, Lua, Perl, Julia, Zig, and GDScript record the
  functions' declared `return_type` where the language has one, a
  receiver typed by a declaration of another file as `receiver_type`
  (parameters, locals, fields, `new T()` and constructor calls), and any
  other receiver as `receiver_unknown` with `receiver_from` when it is a
  call's result. Resolution across files reads return types in each
  language's syntax (`(*Store, error)`, `Store?`, `const Repo&`,
  `std::unique_ptr<Store>`, `!Store`, `?Store`), unwraps `Promise` /
  `Task` / `Future` / `Optional` on `await` / `try`, types a package
  qualifier by the import it names (`*http.Client` with `import
  "net/http"`), and knows each language's built-in types (`String` of
  `java.lang`, `List` of `kotlin`, `Array` of JavaScript, `Future` of
  `dart:core`).
- Python member calls are typed by parameter annotations (`store:
  GraphStore`, `Optional[T]`, `T | None`) and by the attributes a class
  gives `self` (`self.store = GraphStore(...)`, `self.root: Path`, class-body
  annotations, `self.x = param`): a class of another module is
  `receiver_type`, which resolution across files binds (`store.upsert_node()`
  to `GraphStore.upsert_node`), and a receiver of unknown type is
  `receiver_unknown`, as in Rust and JavaScript. In tests and `conftest.py`,
  unannotated parameters named after a pytest fixture take its type
  (`tmp_path` a `pathlib.Path`, `monkeypatch` a `pytest.MonkeyPatch`), and a
  type of a third-party package types a receiver as calls into it.
- A member call on the result of another call is typed by the return type
  that call's function declares: `store_conn(s).execute()` and `conn =
  store_conn(s); conn.commit()` with `def store_conn(...) ->
  sqlite3.Connection` are `sqlite3`'s, `make_store().pool().get()` follows
  `-> Store` and `-> Pool` to `Pool.get`, and `Store::open(p)?.save()`
  unwraps `-> Result<Self>` to `Store.save`. Rust functions record their
  `return_type`; a Rust method of what a package returned
  (`map.entry(k).or_default().push(v)`) is the package's. Such a call is no
  longer bound by a visible name first (`store_conn(s).commit()` was a
  protocol's `commit`).
- Python calls on a class a Rust extension exports (`#[pyclass(name =
  "GraphStore")]`) that no Python class of the name answers bind to its
  `#[pymethods]` (`store.upsert_node()` to `PyGraphStore.upsert_node`).
- A method call on a receiver of unknown type whose name is a method of a
  standard type (`names.iter()`, `line.strip()`, `data.get("k")`,
  `items.map()`) points at the package, `MEDIUM`, unless a function of that
  name is visible to the calling file (declared there, or in a file it
  imports or reaches through re-exports), which it may be instead. In Rust, a name a `use super::*` brings in from a
  module that imported it from a crate (`HashMap::new()` in `mod tests`)
  points at that crate.
- A method call on a receiver of unknown type (a loop variable, a closure
  parameter) takes the package nearly every call of that method on a
  typed receiver reaches (`child.kind()` in `for child in
  node.children(..)` is `tree_sitter`'s when `Node::kind` is 95% of the
  `kind` calls seen), `MEDIUM` with `inferred_from: "observed_method"`,
  unless a function of that name is visible to the calling file. The
  return-type pass also reads a package a declaring file imports through a
  glob (`use crate::*`), follows unwrapped package results
  (`stmt(..)?.query_map(..)`), and calls in macro arguments record their
  receiver's call too.
- Rust calls on a type the extractor could not follow reach the standard
  library: a method a repository type lacks is that of the standard type it
  dereferences to (`impl Deref for FilePath { type Target = str; }`,
  `file_path.as_str()`), or of the `Result` a fallible constructor returns
  (`GraphStore::open(p).expect(..)`). A type written with its crate
  (`node: tree_sitter::Node<'_>`) types its variable as a `use` of it would.
- A Rust call of an enum variant (`JvmReceiver::Local(x)`) is a call of
  the enum it constructs, with the variant in `enum_variant`, as
  `Store::new(..)` is of its type; enums record their `variants`.
- A Rust closure bound by `let` in a function body (`let call = |x| ...;`)
  is a function of that body (`run.call`), as a nested `fn` is: `call(x)`
  binds to it, and the calls in the closure are its own, as for a Python
  `name = lambda`.
- A symbol named through a package that only re-exports it resolves to its
  declaration: `from dagayn.parser import NodeInfo` was
  `dagayn/parser/__init__.py::NodeInfo`, a node that does not exist; the
  `__init__.py`'s own imports (named, star, and `_LAZY_EXPORTS`-style tables
  of a module `__getattr__`) lead to `dagayn/parser/_base/types.py::NodeInfo`,
  and a class the module `__getattr__` defines is reached too.
- Objective-C++ `.mm` files are indexed, parsed with the Objective-C
  grammar (on real `.mm` files it recovers more than the C++ grammar).
- C++ test cases are named by their case, not by their framework macro:
  googletest `TEST(Suite, Name)` is `Suite.Name`, Boost.Test cases take
  their first argument, and a Catch2 / doctest `TEST_CASE("name") { }` is a
  Test node that owns its block's calls. Before, every case in a file was
  one node named `TEST`, and Catch2 cases had no node.
- The REFERENCES a Terraform `import`, `moved`, or `removed` block emits
  carry `terraform_kind`.
- Rust calls resolve across files. `use` paths are resolved to module files
  by following the crate's `mod` declarations (`#[path]` included) and the
  workspace's library crates; `pub use` re-exports and `use super::*` globs
  are followed during resolution. Receivers typed by a parameter, a
  `Type::new(..)` / `?` / `.unwrap()` binding, an enum variant, or a field of
  a struct declared in the file bind to that type's method; `module::f()` and
  `Type::f()` paths, `use ... as` aliases, functions passed as values, and
  calls inside macro arguments (`assert_eq!(f(x), 1)`, `json!`, `format!`)
  are extracted. Type references reach types of other files too (imported,
  named by path such as `types::Edge` or `NodeKind::File`, or inside macro
  arguments), and supertraits (`trait A: B`) are INHERITS edges. Measured
  against rust-analyzer's references on this
  repository, recall of function-to-function edges goes from 45% to 95% at
  99.9% precision and of type references from 24% to 96%; on a second
  850-file workspace, calls go from 53% to 91% and type references reach
  93%.

### Fixed

- Python: calls to a name imported relatively (`from .graph import
  helper`) resolve like those of an absolute import; they were left bare.
  Bare names also see what a package's `__init__.py` imports.
- Rust: dependencies declared as `tree-sitter.workspace = true` count as
  the package's dependencies, and `let Some(x) = ...` no longer types `x`
  as the `Option` it came from.
- Python: a method call on a receiver of unknown type (`plugin.run()`,
  `make().read_text()`) no longer binds to a same-named function of the
  file, and neither does a call on a receiver typed by a class of another
  file (`store.close()` with `store: GraphStore` to a test's `_NoClose.close`).
- Rust: a method call on a receiver of unknown type (`tx.commit()`) no
  longer binds to a same-named method of this repository, a bare call no
  longer resolves to a method or to a function of another module (`mod
  tests`), a macro (`matches!`) is not the function of the same name, a
  type of another crate (`io::Error::new`, `Instant::now()`) is not a
  same-named type here, and a local variable passed as an argument is not a
  reference to a same-named function.
- Inheritance bases are named without their type arguments. Kotlin
  `class A : B<String>()` inherited `String`; Swift and Dart made type
  arguments bases (`Q<Int>` also inherited `Int`); Java kept the base as
  written, generics and line breaks included. Dart `implements` emits
  IMPLEMENTS again, as it did before the Rust port.
- Declarations inside a function body are local to it in Rust, Lua,
  Kotlin, Swift, Dart, Scala, Zig, Go, R, and Java (local classes): two
  functions' `helper`s are `a.helper` and `b.helper` instead of one shared
  name. A call binds to a function nested in the caller before any other of
  that name; Python's `b` calling its own `helper()` was bound to
  `a.helper`.
- Nodes sharing a qualified name (overloads, multi-clause Elixir
  functions, `#ifdef` alternatives, a Swift type and its extensions) merge
  into one node (`merged_declarations: n`) instead of the graph keeping
  whichever was written last. Go's blank identifier `_` is not a node.
- A member of a type declared in another file (a Go method on a receiver
  from a sibling file, an out-of-line C++ `Widget::draw`, a Rust impl, a Lua
  `M.f`) is contained by its File node; the CONTAINS edge used to start at a
  `file::Type` node that does not exist.
- Symbols invented by error recovery are gone: a C/C++ keyword read as a
  function name (`export namespace` under `#if`), a C++ base named after
  the last `::` segment of its template arguments, a Perl callee spanning an
  expression, an Elixir `fun.(x)` call with an empty target, and names or
  targets spanning lines in a file mid-edit. An unparseable notebook keeps
  its File node.
- Terraform `import` blocks no longer emit an IMPORTS_FROM to the
  provider-side import id, and `moved` no longer links two raw addresses.
- After an extractor version bump, the incremental update also indexes
  files the new version owns that the graph does not hold yet.

### Changed

- `TESTED_BY` follows resolution: a test's call that stays unresolved
  (a bare `helper`, a package) no longer leaves a `TESTED_BY` from a symbol
  that is not a node, and a call a later update resolves gets its
  `TESTED_BY` back. Dead-code analysis reads a test's unresolved calls from
  `CALLS`.
- JavaScript / TypeScript parsing is about 20% faster: the type walk no
  longer re-descends from the root for every node.
- Extractor versions: a new `shared` version covers every language (the
  passes applied after each extractor), now 2; JavaScript / TypeScript 8,
  Java 4, Kotlin 4, C# 5, Dart 4, Python 8, Go 7, Rust 17, Lua 4, Julia 4,
  Zig 4, Ruby 5, C / C++ / Objective-C 6, Swift 3, Perl 3, Elixir 2,
  Scala 3, R 2, PHP 2, GDScript 2; Terraform and Bash are tracked from
  version 1. Existing graphs re-parse once on the next update.

## 6.2.0 — 2026-09-30

### Added

- Shared libraries built from C, C++, and Objective-C sources are linked to
  the code that loads them, so the impact of a C change reaches its Python
  callers. Manifest bridges (`manifest_kind: "native_library"`) read CMake
  `add_library(NAME SHARED|MODULE ...)` (and a plain `add_library` under
  `BUILD_SHARED_LIBS`) with `set` / `list(APPEND)` / `file(GLOB)` variables,
  `target_sources`, and `OUTPUT_NAME`; Meson `shared_library`,
  `shared_module`, `both_libraries`, and `library` (unless
  `default_library=static`); and `cc` / `clang` / `gcc` command lines with
  `-shared` / `-dynamiclib` / `-bundle` in Makefile recipes (`$@`, `$^`,
  `$<`, and simple variables expanded; `foo.o` mapped to `foo.c`), justfiles,
  and package.json scripts. Each records the library name and its source
  files. `native_bindings` then writes `loads_shared_library` from a loader
  naming `libNAME.so` / `.dylib` / `.dll` in any language, and, for Python,
  `calls_native_function` from calls in the loading file to the library's C
  symbols.
- The C / C++ / Objective-C extractor records `ffi_export` (`abi: "c"`) on
  functions with external C linkage: free functions that are not `static`
  or `visibility("hidden")`, and in C++ only those inside `extern "C"`. It
  moves to extractor version 1.

- C# P/Invoke declarations reach the native function they bind. A method
  with `[DllImport("lib", EntryPoint = "sym")]` or `[LibraryImport("lib")]`
  (the library also given as a `const string` in the file) emits a
  `loads_shared_library` bridge carrying the C symbol (`EntryPoint`, else the
  method name), and `native_bindings` writes `calls_native_function` from the
  method to that symbol in the library. The C# extractor moves to version 1.
- Java `native` methods and Kotlin `external fun` reach their JNI
  implementation. The extractors record `ffi_import` with the JNI symbol
  (`Java_com_example_Outer_00024Inner_method`; Kotlin top-level functions in
  the file facade `FileKt` or `@file:JvmName`, companion members in
  `Companion` unless `@JvmStatic`), and `native_bindings` binds it to the one
  C-ABI function of that name, or of an overload's `name__signature`, in C,
  C++ `extern "C"`, or Rust `#[no_mangle]`, anywhere in the repository. The
  Java and Kotlin extractors move to version 1.

- JavaScript / TypeScript calls into Node.js addons written in Rust reach
  the Rust function. For a `cdylib` crate depending on `napi` or `neon`,
  manifest bridges record the package names it is imported by (its
  package.json `name`, in the crate directory or the one above, and `file:`
  dependencies on it), its glue (`main` / `types`; `index.js` /
  `index.d.ts` by default for napi-rs), and its `.node` files (neon's
  `main` or `index.node`, napi-rs's `<binaryName>.<platform>.node`).
  `native_bindings` then writes `loads_native_module` and
  `calls_native_function` (`bridge_kind: "node_addon"`) from imports of the
  package, the glue (also when the glue is committed and the import resolves
  to it), or the `.node` file, and from calls to the imported names.
- The Rust extractor records `ffi_export` with `abi: "napi"` on `#[napi]`
  functions and classes (not `#[napi(object)]`), methods of a `#[napi]
  impl` (`#[napi(constructor)]` as `constructor`), `#[neon::export]`
  functions, and the function a neon `cx.export_function("name", f)`
  registers, under the camelCase name napi-rs and neon expose unless
  `js_name` / `name` overrides it. The Rust extractor moves to version 3.

- Node.js addons built with node-gyp are linked the same way. Manifest
  bridges read `binding.gyp` targets (`loadable_module` / `shared_library`)
  as native libraries (`build_system: "node-gyp"`) with the package.json
  beside them and their `build/Release|Debug/<target>.node` outputs. The
  C / C++ extractor records `ffi_exports` with `abi: "napi"` on functions
  registered as addon exports (`napi_create_function`,
  `napi_property_descriptor` initializers, `DECLARE_NAPI_METHOD`,
  node-addon-api `exports.Set(..., Napi::Function::New(env, Fn))`,
  `NODE_SET_METHOD`, `Nan::SetMethod`) and moves to extractor version 2. The
  JavaScript extractor emits `loads_node_addon` for
  `require("bindings")("name")` and `bindings("name")` and moves to version
  3. `native_bindings` links the loading file to the addon and binds calls
  in it: to imported names, and to bare names such as `addon.hello()` on a
  CommonJS `require` that exactly one loaded addon exports.

- WebAssembly code calling into JavaScript reaches the JavaScript that
  implements the call. A declaration in a
  `#[wasm_bindgen(module = "/js/util.js")] extern "C"` block records
  `ffi_import` (`js_name` respected; methods, constructors, accessors, and
  `js_namespace` globals skipped), and Go `//go:wasmimport module name`
  records `ffi_import` too. `native_bindings` writes `wraps_foreign_api`
  from the Rust declaration to the function of that name in the module
  (a path from the crate root), and from the Go declaration to the one
  JavaScript function `name` defined in an object literal under the key
  `module` (the import object). The Rust extractor moves to version 4 and
  Go to version 2.

- C and C++ compiled to WebAssembly by Emscripten are linked to their
  JavaScript callers. Manifest bridges read `emcc` / `em++` command lines
  in Makefile recipes, justfiles, and package.json scripts
  (`build_system: "emscripten"`), recording the sources, the glue and
  `.wasm` outputs `-o` implies, and `-sEXPORTED_FUNCTIONS`. The JavaScript
  extractor emits `calls_wasm_export` for `ccall("name")` / `cwrap("name")`
  and moves to version 4. `native_bindings` links a file importing the glue
  or fetching the `.wasm` to the module, and binds `Module._name(...)`,
  `ccall("name")`, and `cwrap("name")` in it to the C function, limited to
  `EXPORTED_FUNCTIONS` when the build lists them.

- Rust calling C through `extern "C"` reaches the C function. The Rust
  extractor records `ffi_import` (`abi: "c"`) on declarations in a C-ABI
  `extern` block (`"C"`, `"system"`, bare `extern`), with the symbol
  (`#[link_name]` respected) and the `#[link(name = "...")]` library, and
  moves to version 5. Manifest bridges read `build.rs`
  `cc::Build::new().file(...).files([...]).compile("name")` and
  `cxx_build::bridge(...)` chains as libraries linked into the crate beside
  them (`build_system: "cc"` / `"cxx"`). `native_bindings` binds the
  declaration to the C-ABI function with that symbol, looking first among
  the sources the crate's `build.rs` compiles, then the sources of the
  `#[link]` library, then the whole repository, and requiring exactly one
  match in the first scope that has any.

- cxx bridges link Rust and C++ both ways. In a `#[cxx::bridge]` module the
  Rust extractor records `ffi_import` (`abi: "cxx"`) on `extern "C++"`
  functions, with `class` for methods (`self: Pin<&mut T>`, `self: &T`),
  and `ffi_export` on `extern "Rust"` declarations; it moves to version 6.
  Within the sources the crate's `build.rs` compiles with `cxx_build`,
  `native_bindings` binds each `extern "C++"` declaration to the free C++
  function or `T::method` of that name, and C++ calls to an `extern "Rust"`
  name to the crate's Rust function.

- Go calling C through cgo, and C calling Go back, are linked. The Go
  extractor records `receiver: "C"` on `C.f(...)` calls and, on the File
  node, the libraries the cgo preamble links (`#cgo ... LDFLAGS: -lNAME`,
  `cgo_libraries`); it moves to version 3. `native_bindings` binds
  `C.f(...)` to the C-ABI function `f`, looking first among the C files of
  the package directory (which cgo compiles), then the sources of the
  `-l` libraries, then the whole repository, requiring exactly one match in
  the first scope that has any; and binds a call in a C file of the package
  directory to the Go function a `//export` declares.

- Python calls into C and C++ extension modules written with pybind11,
  nanobind, or the CPython C-API reach the C / C++ function. The C / C++
  extractor records the module a file defines (`PYBIND11_MODULE(name, m)`,
  `NB_MODULE(name, m)`, `PyInit_name`) as `python_module` on the File node,
  and `ffi_exports` with `abi: "python"` on what it registers: `m.def("name",
  &Fn)`, `py::class_<T>(m, "Name")` / `nb::class_`, and `PyMethodDef`
  entries `{"name", Fn, METH_..., doc}` (class methods are not module
  attributes and are skipped). It moves to extractor version 3.
  `native_bindings` then binds Python imports of the module and calls to its
  attributes the same way as for PyO3.

- setuptools-rust extensions are linked like maturin ones: manifest bridges
  read `RustExtension("pkg._core", "rust/Cargo.toml")` in `setup.py` and
  `[[tool.setuptools-rust.ext-modules]]` `target` / `path` in
  `pyproject.toml` (`manifest_kind: "setuptools-rust"`) and give the crate
  that Python module name.
- cffi's `ffi.dlopen("libfoo.so")` on an `FFI()` instance is a
  `loads_shared_library` bridge, so calls through the returned library bind
  to the C functions like `ctypes` ones. The Python extractor moves to
  version 2.

- FFI from Julia, LuaJIT, Dart, Deno, and Bun reaches the C function.
  Julia `ccall((:sym, "lib"), ...)` and `@ccall lib.sym(...)` now name the
  library (they were a LOW `<dynamic:ccall>` bridge) and carry the C
  `symbol`; LuaJIT `ffi.load("lib")`, Dart `DynamicLibrary.open("lib")`,
  `Deno.dlopen(...)`, and Bun's `dlopen(...)` emit `loads_shared_library`;
  a Dart `@Native(symbol: "sym") external` function records `ffi_import`.
  `native_bindings` binds calls in a Deno / Bun / LuaJIT loader's file to
  the library's C symbols by name, as for Python, and binds Julia calls and
  Dart externals to their symbol. Julia, Lua, and Dart get extractor
  version 1; JavaScript moves to 5.

- Zig is linked to C both ways. The Zig extractor records `ffi_export`
  (`abi: "c"`) on `export fn`, `ffi_import` on `extern fn` / `extern "lib"
  fn`, and `c_import` on calls through a `const c = @cImport(...)`; it gets
  extractor version 1. Manifest bridges read `build.zig`: shared libraries
  (`addSharedLibrary`, or `addLibrary` with `.linkage = .dynamic`) built
  from a Zig root source (`build_system: "zig"`), and the C sources
  `addCSourceFile` / `addCSourceFiles` compile into the build
  (`build_system: "zig-c"`). `native_bindings` binds `extern fn` and
  `@cImport` calls to the C function, looking first among the build's C
  sources, and lets `ctypes` and other loaders reach a Zig shared library's
  `export fn`s.

- Kotlin, Swift, and Python calls into Rust through UniFFI reach the Rust
  item. The Rust extractor records `ffi_export` (`abi: "uniffi"`) on
  `#[uniffi::export]` functions and impl methods and on
  `#[derive(uniffi::Object | Record | Enum | Error)]` types, and the
  `setup_scaffolding!("ns")` namespace on the File node; it moves to
  version 7. Manifest bridges record, for a crate depending on `uniffi`, its
  namespace (UDL `namespace`, else the library name) and the Kotlin package
  / Swift module `uniffi.toml` sets. `native_bindings` links Kotlin files
  importing the package (`uniffi.<namespace>` by default) and Swift files
  importing the module to the crate, and binds their calls to a function's
  lowerCamelCase name or a type's name; Python imports the namespace module
  as for PyO3, under the Rust names.

- WebAssembly hosts reach the guest code they embed. The Rust, Python, and
  Go extractors emit `loads_wasm_module` for a call (or Rust
  `include_bytes!`) with a string argument naming a `.wasm` file, and
  `calls_wasm_export` for an export looked up by name: wasmtime
  `get_typed_func` / `get_func` / `get_export`, wasmer `get_function` /
  `get_typed_function`, Python `instance.exports(store).get("name")` and
  wasmer's `instance.exports.name(...)`, Go wazero `ExportedFunction` and
  wasmtime-go / wasmer-go `GetFunc` / `GetExport` / `GetFunction`. Manifest
  bridges give a `cdylib` crate built with `cargo build --target wasm32-*`
  (in a package.json script, Makefile, or justfile, selected by `-p`,
  `--manifest-path`, or the directory it runs in) or with a `wasm32-*`
  `[build] target` in `.cargo/config.toml` its
  `target/<triple>/{release,debug}/<lib>.wasm` outputs. `native_bindings`
  links the host to the guest crate and binds export lookups to the Rust
  `#[no_mangle]` function (or Go `//go:wasmexport`, AssemblyScript
  `export`) of that name. The Rust extractor moves to version 8, Python to
  3, and Go to 4.

- WebAssembly components written in Rust are linked through the WIT
  interfaces both sides' generated bindings name. In a file using component
  bindings (`wit_bindgen::generate!`, `wasmtime::component::bindgen!`,
  cargo-component's `bindings`), the Rust extractor records `ffi_export`
  with `abi: "wit"` and the interface on functions of
  `impl exports::<ns>::<pkg>::<iface>::Guest` (a bare `Guest` is a world
  export), `abi: "wit_host"` on functions of `impl <ns>::<pkg>::<iface>::Host`
  and `<World>Imports`, and emits `calls_component_export` for wasmtime's
  `call_<name>(...)`, with the interface accessor it is called on
  (`example_calc_ops()`) as a hint; it moves to version 9.
  `native_bindings` binds a host's `call_add` to the guest's `add` in the
  matching interface, and a guest's `example::calc::logging::log(...)` to
  the host's `Host` implementation.

- Ruby's ffi gem reaches the C function: `attach_function :name, [...], :ret`
  (or `attach_function :name, :c_symbol, ...`) in a module now defines the
  module method `name`, with `ffi_import` naming the C symbol and the
  module's `ffi_lib` library, and `native_bindings` binds it like a Rust
  `extern "C"` declaration. Library names in `#[link]` / `extern "lib"` /
  `ffi_lib` are matched by stem (`libfastsum.so` names `fastsum`). The Ruby
  extractor moves to version 2.

### Changed

- Go `os.ReadFile("x.wasm")` is a `loads_wasm_module` bridge instead of
  `reads_file`.
- A shared-library loader outside Python (Java `System.loadLibrary`, ...)
  still links to the library, but calls in its file are no longer bound to
  the library's C symbols by bare name: JNI and similar bindings name their
  symbols differently, so a same-named call was a coincidence.

### Fixed

- C# calls on a variable of a type declared in another file
  (`var n = new Native(); n.Total()`, `Native n`, a `Native` parameter) and
  the constructor `new Native()` resolve across files: the local type
  bindings only remembered types the same file declares, so these stayed
  bare names. Such variables are now bound by type name and their calls
  carry `receiver_type`, and a constructor binds to the class. The C#
  extractor moves to version 3.
- Calls on a named type now resolve across files in Ruby and C#:
  `Fast.fast_sum(...)` and `Native.Total(...)` were left as bare names when
  the definition lived in another file, since a Ruby `require` or a
  namespace-less C# file does not make that file visible. The Ruby and C#
  extractors record `receiver_type` on such calls (Ruby moves to version 3,
  C# to 2), and bare-name resolution then considers only that type's
  methods in the caller's language, binding a single one at `MEDIUM` even
  when no file is visible. A call on a type with no such method in the
  repository (`Math.Max`) is no longer bound to an unrelated visible
  function of the same name.
- Ruby calls are named by their method: `xs.size` was recorded as a call
  to `xs`, and a call on a constant receiver (`Fast.fast_sum(...)`) was
  dropped. The Ruby extractor gets extractor version 1.
- Declarations inside a `#[wasm_bindgen] extern "C"` block are no longer
  recorded as Rust exports: they are JavaScript functions Rust imports, so
  a JavaScript call of the same name was bound to the Rust declaration.

## 6.1.0 — 2026-09-30

### Added

- JavaScript / TypeScript calls into Rust compiled to WebAssembly with
  wasm-bindgen are linked, so the impact of a Rust change reaches its
  TypeScript callers. For a crate that depends on `wasm-bindgen`, manifest
  bridges record the package names JavaScript imports it by (the crate name,
  a `wasm-pack build --scope`, and `file:` / `link:` dependencies on its
  output) and its wasm-pack output directories (`pkg`, or `--out-dir`).
  `native_bindings` then writes `loads_native_module` from a file importing
  the package (by name, or by a relative path into the output directory) and
  `calls_native_function` from a call to a `#[wasm_bindgen]` function or
  class (`js_name` respected).
- The Rust extractor records `ffi_export` with `abi: "wasm"` on
  `#[wasm_bindgen]` items and on `pub` methods of a `#[wasm_bindgen] impl`
  (`#[wasm_bindgen(constructor)]` as `constructor`). The Rust extractor moves
  to version 2.
- WebAssembly built from Go, TinyGo, and AssemblyScript is linked the same
  way. Manifest bridges (`manifest_kind: "wasm_build"`) read
  `GOOS=js|wasip1 GOARCH=wasm go build -o out.wasm ./pkg` and
  `tinygo build -o out.wasm -target wasm|wasi ./pkg` from package.json
  scripts, Makefiles, and justfiles, and `asconfig.json` targets or
  `asc entry.ts --outFile out.wasm`, recording each `.wasm` output and where
  its exports live. `native_bindings` then links JavaScript / TypeScript that
  imports the generated glue next to an output (`build/release.js`), or
  loads the output (`fetch("/app.wasm")`, `new URL("./app.wasm", ...)`), to
  that module (`loads_native_module`), and calls in the loading file to its
  exports (`calls_native_function`). A call to an ambient
  `declare function name` binds to the Go function a
  `js.Global().Set("name", js.FuncOf(f))` exposes, when exactly one module
  defines `name`.
- The Go extractor records `ffi_export` for `//go:wasmexport name` (`abi:
  "wasm"`) and `//export name` (`abi: "c"`, also TinyGo's WebAssembly
  export), and `ffi_exports` (`abi: "js_global"`) on the function a
  `js.Global().Set` exposes. The JavaScript extractor emits a
  `loads_wasm_module` `CROSS_ARTIFACT` for a call or `new` whose first
  argument names a `.wasm` file. Go moves to extractor version 1.
- Manifest discovery walks the repository once and prunes ignored
  directories (`node_modules`, ...) instead of walking them once per manifest
  name.

### Changed

- JavaScript / TypeScript symbols imported from a relative module that is
  not in the repository (a build output such as wasm-pack's `pkg/`) are
  qualified by the specifier (`../pkg/mod::name`) with `unresolved_module`,
  instead of staying bare names that post-processing could bind to an
  unrelated same-named function. They are not marked `external`. The
  JavaScript extractor moves to version 2.

## 6.0.0 — 2026-09-30

### Added

- `query_graph_tool` `callers_of` and `importers_of` accept `depth` (1 to 6)
  and return the transitive chain in one call. Rows past hop 1 carry `depth`
  and `via`; `reachability` reports truncation and `depth_limit_reached`.
  Agents no longer need one `importers_of` call per discovered file (11 to 14
  calls per question in the Composer 2.5 replication of the practice1
  experiment).
- With `depth` above 1, `query_graph_tool`'s `next_action` says whether the
  transitive set is closed (`tool: null`), cut off, or stopped at the depth
  limit, instead of the generic `source_of` suggestion. The tool description
  and the managed instruction text say that `standard` lists the same nodes as
  `full`. In 5-run Composer 2.5 checks this did not change behavior: 4 of 5
  runs still asked for `full` first, and both transitive-import runs still
  re-queried intermediate files after the closed answer.
- Python code is linked to the Rust it calls through PyO3 and `ctypes`, so
  the impact of a Rust change reaches its Python callers. A new
  post-processing step (`native_bindings`) writes HIGH `CROSS_ARTIFACT`
  edges: `loads_native_module` from a file importing a maturin module (by
  `module-name`), `calls_native_function` from a Python function to the
  `#[pyfunction]` / `#[pyclass]` it calls, `loads_shared_library` from a
  `ctypes.CDLL("…/libNAME.so")` loader to the `cdylib` crate named `NAME`,
  and `calls_native_function` from calls in that file to the crate's
  `#[no_mangle]` / `#[export_name]` symbols. Manifest bridges add
  `Cargo.toml -> src/lib.rs` (`builds_from_source`) for crates maturin
  builds or that declare a `cdylib`. On this repository, 15 Python files
  now reach `crates/dagayn-py/src/lib.rs` and 37 calls reach its functions
  and `GraphStore` class, where none did before.
- The Python extractor records the module and bound names on
  `IMPORTS_FROM` (`extra.module`, `extra.names`, `extra.alias`) and the
  import alias used as the receiver of a call (`extra.receiver`). The Rust
  extractor records `extra.ffi_export` on `#[pyfunction]`, `#[pyclass]`,
  `#[pymethods]`, `#[no_mangle]`, and `#[export_name]` items. Both
  extractors move to version 1, so the next update re-parses Python and
  Rust files once.

### Changed

- **Breaking:** `query_graph_tool` `detail_level="standard"` returns one row
  per related node, with edge lines folded into `lines` and the edge's
  `confidence_tier`, and omits `edges`, `_hints`, and the `answerability`
  counts. On this repository, `callers_of("dagayn/tools/query.py::query_graph")`
  drops from 25.6k to 9.9k characters and
  `importers_of("dagayn/tools/__init__.py")` from 5.8k to 2.2k. `minimal` returns every row within a
  4,000-token budget instead of the first 5. The previous `standard` shape is
  `detail_level="full"`. `imports_of` rows gain the import `line`.

### Fixed

- A bare call no longer resolves to a method whose class is only declared,
  under the same name, in another language. A Python wrapper class named
  `GraphStore` made the Rust struct's methods look visible, so the builtin
  `open(path)`, `sqlite3` `conn.commit()`, and `Path.open()` were bound to
  `GraphStore.open` / `GraphStore.commit`. On this repository all 1,630
  such Python -> Rust `CALLS` edges (37 plainly wrong, the rest skipping the
  PyO3 layer) are gone.
- `ctypes` / `cffi` / `subprocess` bridges are found when the callee is
  imported by name or through an alias (`from ctypes import CDLL`,
  `import ctypes as ct`).
- `query_graph_tool` resolves a bare name that exactly one node carries
  (`resolution="exact_name"`) instead of returning `ambiguous` with only
  look-alike fuzzy candidates, and reports `results_complete` separately
  from `truncated`.
- A truncated `adp_violations` result suggests rerunning with `top_n` set to
  the total count.
- `dagayn install` refreshes an out-of-date marked instruction section in
  place instead of leaving the first installed text forever.
- Python `from pkg import sub` records its `IMPORTS_FROM` edge to the
  submodule file instead of `pkg/__init__.py`, so `importers_of` on the
  submodule finds it.
- Bare-name resolution marks a unique top-level symbol in the same or a
  directly imported file `HIGH` (`0.9`) instead of `MEDIUM`; methods and
  namespace-only matches stay `MEDIUM`. `query_graph_tool` reports
  `confidence: "high"` when every returned edge is `HIGH` or better.

## 5.0.0 — 2026-09-27

### Added

- First-class Zig parsing: containers (struct/enum/union/opaque/error sets,
  including nested and type-function containers), functions with modifiers,
  named/doc/anonymous tests with `TESTED_BY` edges, `@import` file
  dependencies, and scope-aware call resolution. Previously `.zig` files
  produced only a File node.
- Anonymous default exports are nodes named `default`:
  `export default function () {}`, `export default () => ...`, and
  `export default class { ... }` (whose methods become `default.m`) carry
  `export_default: true` and `anonymous: true`; their calls are no longer
  attributed to the file. Named default exports keep their name and gain
  `export_default: true`. A class expression bound at `const X = class
  [Inner] {}` is `Class X` (`class_expression: true`, `expression_name`)
  with members under `X`, and `new X()` / `x.m()` bind to it. Members of
  unbound class expressions (for example a mixin's `return class extends
  Base { ... }`) are no longer flattened into top-level functions.
- Module-scope object literals with function-valued members are containers:
  `export const api = { get() {}, post: () => {}, put: function () {} }` is
  `Class api` (`type_role: "object"`) holding `api.get`, `api.post`, and
  `api.put`, with one nested level (`api.nested.deep`); `as const`,
  `satisfies`, and `export default { ... }` are covered. Before, `get` was a
  top-level function, `post` / `put` had no node, and a full build resolved
  Express's `app.get(...)` to that flattened `get`. Container members are
  never bare-name candidates (same-file fallback or post-processing
  `resolve_bare_call_targets`); `api.get()`, `api.nested.deep()`, and
  `this.m()` inside a member resolve to the member. Methods of object
  literals inside functions or arguments are no longer top-level nodes;
  their calls stay with the enclosing node. Dead-code analysis skips
  `object`, `namespace`, and `ambient_module` containers.
- Object-literal containers nest: a nested object that holds a
  function-valued member at any depth (up to six levels) is a container, so
  `const api = { a: { b: { c() {} } } }` yields `Class api.a`,
  `Class api.a.b`, and `Function api.a.b.c`, and `api.a.b.c()` resolves.
  Same-file call resolution handles dotted owner paths for every language:
  a bare call prefers the member of the caller's nearest owner
  (`Outer.Inner`, then `Outer`), and a receiver bound to a dotted owner
  (`Outer.Inner::m`) resolves when the root is a same-file declaration.
  JavaScript / TypeScript class members now record the full owner path of
  their class in `parent_name`.
- TypeScript / JavaScript decorators are metadata and references. Classes,
  methods, and function-valued fields record `extra.decorators` (callee
  names, as for Python: `["Controller"]`, `["ng.Component"]`), a class
  lists its non-function fields' decorators in `member_decorators`, and each
  decorator is `REFERENCES decorated -> decorator`
  (`relationship_role: "decorator"`) instead of a `CALLS` edge from the file;
  calls in decorator arguments belong to the decorated node (the class for
  class and field decorators). NestJS handlers (`@Get`, `@Post`, `@Put`,
  `@Delete`, `@Patch`, `@Options`, `@Head`, `@All`, `@MessagePattern`,
  `@EventPattern`, `@Cron`, `@Interval`, `@Timeout`, `@OnEvent`,
  `@Process`, `@Processor`, `@SubscribeMessage`, `@WebSocketGateway`) and
  Angular `@HostListener` methods are flow entry points even when called,
  and decorated NestJS / Angular classes and handlers are not dead-code
  candidates. `@Entity()`-style decorators on exported classes now mark
  them as data containers.
- JavaScript / TypeScript nodes fill the `modifiers` column (`static`,
  `async`, `*`, `get`, `set`, `readonly`, `public` / `private` /
  `protected`, `override`, `declare`, `abstract`, `accessor`) and mark
  exported declarations with `extra.exported: true` (`export ...` and local
  `export { name }` clauses).
- TypeScript type aliases are `Type` nodes (`type_role: "alias"`) with an
  `alias_form` (`object`, `union`, `function`, `mapped`, ...); only
  object-shaped aliases carry `container_role: "data_container"`. They were
  `Class` nodes (`type_role: "type_alias"`) marked as data containers
  whatever their shape, and method signatures of an alias's object type are
  no longer `Function` nodes. `const enum` records `const_enum: true`.
  Bare `INHERITS` / `IMPLEMENTS` resolution in post-processing falls back to
  `Type` nodes when no class matches, so `interface X extends Props` still
  resolves to an imported alias.
- TypeScript namespaces and ambient declarations are modeled.
  `namespace Outer {}` / `module Legacy {}` are `Class` nodes
  (`type_role: "namespace"`), `namespace A.B.C {}` yields nested `A`, `A.B`,
  `A.B.C`, and a namespace declared twice in a file is one node; their
  members (functions, classes, object containers, nested namespaces) live
  under the owner path (`Outer.helper`, `Outer.Inner.run`,
  `Outer.Deep.deepFn`) instead of being flattened to the top level, and
  same-file `Outer.helper()`, `A.B.C.abc()`, and `new Outer.Inner()` resolve.
  `declare module "x" {}` and `declare global {}` are
  `type_role: "ambient_module"` (`global.Window`). Declarations inside
  `declare ...`, ambient modules, and `.d.ts` / `.d.mts` / `.d.cts` files
  carry `ambient: true`; `.d.ts` File nodes carry `declaration_file: true`
  and `export as namespace X` records `umd_global: "X"`. Dead-code analysis
  skips ambient declarations and `.d.mts` / `.d.cts` files.
- TypeScript signature types are `REFERENCES` edges. Parameter, return, and
  type-predicate types of functions and methods (overloads merged into one
  node), class fields, parameter properties, interface property and index
  signatures, type-parameter constraints and defaults, heritage type
  arguments (`implements Service<User>`), and type alias right-hand sides
  yield `REFERENCES owner -> type` with `relationship_role:
  "type_reference"` (`"type_query"` for `typeof X`) and `type_positions`, the
  positions the type appears in (one edge per source and target). Names
  resolve through enclosing namespaces, same-file declarations, and
  named / default / namespace imports and re-exports (`ns.Type`,
  `Outer.Inner`); builtin, global, and external-package types, undeclared
  names, and type parameters produce no edge. A module that depends on
  another only through types is now visible to impact radius and
  `infra_dataflow` metrics, and dead-code analysis no longer reports a class
  used only as another file's field or return type; `strict_static` SAP /
  SDP and `CALLS` flows do not change. The TypeScript parity fixture gains 18
  edges (377 to 395, +4.8%); `dagayn-vscode/` gains 221 (4,646 to 4,867,
  +4.8%).
- TypeScript body types are `REFERENCES` edges too, in the same form:
  variable annotations, `as` / `<T>x` assertions, `satisfies`, call and
  `new` type arguments (`pick<UserId>()`), and `instanceof` right-hand
  sides (also in JavaScript) yield `type_positions` `variable_annotation`,
  `as`, `satisfies`, `type_argument`, and `instanceof`. Following the
  local-declaration rule, the types named by local interfaces, type
  aliases, and enums (`local_declaration`), local classes, local functions,
  callbacks, and object-literal methods in a body belong to the enclosing
  node, and local names are never targets. A module-scope binding's
  annotation (`const h: Handler = () => ...`, `const api: Api = { ... }`)
  belongs to the node the binding becomes. The TypeScript parity fixture
  gains 5 more edges (395 to 400; +6.1% over both changes);
  `dagayn-vscode/` gains 99 (4,867 to 4,966; +6.9% over both).
- JavaScript / TypeScript calls and references into external packages are
  `pkg::symbol`: `useState` from `react` is `CALLS -> react::useState`,
  `fs.readFile()` on `import * as fs from "node:fs"` is
  `node:fs::readFile`, a default import or `require` binding called alone is
  `pkg::default` (`express::default`), subpaths and scopes keep the
  specifier as written (`lodash/fp::map`, `@testing-library/react::render`),
  and JSX components and decorators follow the same rule
  (`antd::Form.Item`, `@nestjs/common::Injectable`). The edges carry
  `extra.external: true` and `extra.external_package` (the package name
  without a subpath). Before, the bare name could be bound by
  post-processing to an unrelated project symbol of the same name (a test's
  `render` became `CALLS -> ClassComp.render`, and `TESTED_BY` marked that
  method as tested); `::` targets are never bare-resolved, and they are
  demoted to `LOW` because no node exists. A specifier counts as external
  only when it is a package name that resolves to no file and matches no
  tsconfig `paths` alias or `baseUrl` directory. Calls from tests into
  packages no longer produce `TESTED_BY`, and dead-code analysis and the
  `callers_of` / `inheritors_of` name fallbacks ignore external edges, so
  `date-fns::format` no longer keeps a project `format` alive.
  `callers_of("react::useState")` lists the package symbol's callers.
  A method on a value returned by a package call (`app.get()` after
  `const app = express()`) keeps its bare name, and external types still
  produce no `REFERENCES` edge. The TypeScript parity fixture keeps 400
  edges (14 change target); `dagayn-vscode/` turns 835 edges external and
  loses 120 dangling `TESTED_BY` edges (4,942 to 4,824).
- JavaScript / TypeScript bindings of wrapped functions are `Function`
  nodes: `const Comp = memo(function Inner() {})`, `memo(() => ...)`,
  `forwardRef((props, ref) => ...)`, `React.memo(...)`, `observer(...)`, and
  nested wrappers give `Function Comp` with the wrapped function's
  parameters and body and `extra.wrapped_by` (`["memo", "forwardRef"]`), so
  `<Comp />` and `import { Comp }` resolve and the body's calls belong to
  `Comp` instead of the File. A wrapper is any call whose first argument is
  an inline function literal and whose callee is a plain identifier or a
  member of an imported binding or `React`; `items.map(x => ...)` and
  `compose(a, b)` are not. The wrapper call itself stays `CALLS File ->
  react::memo`. `export default memo(function Page() {})` is
  `Function default`. JavaScript class fields holding a function
  (`handle = () => {}`, `handle = function () {}`) are methods
  (`Class.handle`), as they already were in TypeScript, and a class with a
  function-valued field is no longer marked as a property-only
  `data_container`. The TypeScript parity fixture gains 3 nodes and 3 edges
  (`Memo`, `Fwd`, a `memoize`-wrapped `wrapped`), the JavaScript one 2 nodes
  and 2 edges.
- JavaScript / TypeScript module resolution reads tsconfig `baseUrl` on
  its own: with `"baseUrl": "src"`, `import "services/user"` resolves to
  `src/services/user.ts` (before, only `paths` patterns were applied, so
  such imports stayed unresolved and their calls bare). `baseUrl` is the
  fallback for specifiers that no `paths` pattern matches, and only an
  existing file counts, so package names stay external. The nearest
  directory with a `tsconfig.json`, `tsconfig.app.json`, or (new)
  `jsconfig.json` supplies the options; within it, a solution-style
  `tsconfig.json` without `compilerOptions` no longer hides the `paths` of
  `tsconfig.app.json`. `extends` chains are still not followed.
- Graphs record the extractor versions they were parsed with (metadata
  `extractor_versions`, for example `javascript=1`). When the running parser's
  extractor is newer, `dagayn update` re-parses every indexed file that
  extractor owns, including unchanged ones, and the sync assessment reports
  `commit_drift` with `extractor_drift: ["javascript"]` until it has (reason
  code `graph_built_by_older_extractor`, and a line in `dagayn status`), so
  session prepare and MCP auto-prepare catch up. Graphs built before this
  change count as version 0: the first update after upgrading re-parses
  their JavaScript / TypeScript / Vue / Svelte files once, which replaces the
  qualified names the TypeScript changes above renamed without a
  `--force-full-build`.

### Removed

- Luau (`.luau`) and Solidity (`.sol`) support: their parsers, pinned
  tree-sitter grammars, and fixtures are gone. Such files are no longer
  parsed into the graph.

### Changed

- Package dependency cycles are gone (ADP violations 12 → 0). Internal import
  paths moved: `dagayn.main` → `dagayn.server.main`; `state_types`,
  `bridge_types`, `cross_artifact`, and `dependency_profiles` →
  `dagayn.contracts.*`; queue task execution and `run_worker` →
  `dagayn.tools.queue_worker`; ignore-pattern helpers →
  `dagayn.parser.ignore` (still re-exported from `dagayn.incremental_files`).

### Fixed

- Parser misses fixed across Python, Rust, Go, Java, C/C++, C#, Kotlin, Scala,
  Swift, Dart, PHP, Ruby, Perl, Lua, R, Julia, Elixir, GDScript,
  Bash, Terraform, and Markdown: nested types keep dotted scopes and
  parent-sourced `CONTAINS` edges, missing definition forms (constructors,
  operators, guarded/short-form functions, objects, traits, extensions) are
  emitted, inheritance clauses produce `INHERITS`, and call resolution no
  longer binds foreign receivers or dynamic commands to local symbols.
  Terraform ignores for/dynamic iterators as resource references, and Markdown
  slugs follow GitHub rules for closing hashes and inline links.
- Markdown link extraction skips inline code spans and fenced code blocks, so
  documented link examples no longer create dangling `IMPORTS_FROM` edges.
- TypeScript method signatures inside type literals are no longer nodes.
  `function f(p: { m(): void })` created a top-level `Function f.ts::m`
  (merged into `overloads: 2` when the overloads repeated the literal),
  `interface I { p: { inner(): void } }` created `I.inner`, and parameter,
  return, variable, and callback types did the same. Only the direct
  members of an `interface` body are method nodes; `type T = { m(): void }`
  keeps giving `Type T` alone. The types named inside a literal remain
  `REFERENCES` from the owning declaration.
- `TESTED_BY` edges now follow the `CALLS` edges that post-processing's
  bare-name resolution binds. Parsers derive `TESTED_BY target -> test`
  from each call a test makes, so a bare call target (for example a
  TypeScript `box.helper()` on an untyped local, or any other call that
  only post-processing resolves) kept a bare `TESTED_BY helper` source that was
  demoted to `LOW`, while the call itself pointed at `Box.helper`: the
  symbol looked untested. `resolve_bare_call_targets` now rewrites such a
  `TESTED_BY` edge (same test, file, line, and name) to the resolved
  qualified name with the call's confidence, drops it when that would
  duplicate an existing edge, and leaves it bare while its own call is
  unresolved. The pass applies to every language and also repairs graphs
  whose calls were resolved by an earlier run.
- JavaScript / TypeScript test detection covers more files and runner
  forms. Test files now include `*.test.*` / `*.spec.*` / Cypress `*.cy.*`
  with any JS / TS extension (`.tsx`, `.jsx`, `.mjs`, `.cjs`, `.mts`,
  `.cts`), `__tests__/`, `e2e/`, and `cypress/` directories (before,
  `App.test.tsx` was not a test file and its `it(...)` calls were `CALLS
  File -> it`); the flow and dead-code test-file patterns accept the same
  suffixes. `test.each(table)("adds %i", fn)` and tagged-template `.each`
  are one `Test test:adds %i@L9` spanning the outer call, and their bodies'
  calls belong to it (before, `test@L9` covered only the inner call and the
  body was attributed to the `describe`). `suite`, `specify`, `context`,
  `fit` / `xit`, `fdescribe` / `xdescribe`, Playwright `test.describe.only`,
  and identifier titles (`describe(UserService, fn)`) are recognized, and
  chained modifiers are recorded as `extra.test_modifiers`. Hooks
  (`beforeEach`, `afterAll`, `test.beforeEach`), `test.step`, and
  Playwright `test.skip()` inside a body are no longer `CALLS` / `TESTED_BY`
  targets or `Test` nodes; assertion and mock calls (`expect(...).toBe()`,
  `vi.fn()`, `jest.mock()`, `cy.get()`) keep their `CALLS` edge with
  `test_api: true` but no longer produce `TESTED_BY` edges.
- `.cjs` files are parsed as JavaScript and `.mts` / `.cts` files as
  TypeScript; `.d.mts` / `.d.cts` are declaration files like `.d.ts`
  (`declaration_file: true`, every node `ambient`). Before, these files were
  skipped by `dagayn build` / `update`, so imports that resolved to them (for
  example `./util.mjs` backed by `util.mts`, or `./conf.cjs`) pointed at files
  with no nodes. The extensions are added to both the Rust and Python
  language tables and to the file-target suffix lists.
- JavaScript / TypeScript `require("./m")`, dynamic `import("./m")`, and
  TypeScript `import x = require("./m")` with a string-literal specifier are
  `IMPORTS_FROM` edges (`extra.import_kind`: `"require"`, `"dynamic"`,
  `"import_equals"`), including a `require` inside a function; before, they
  produced a `CALLS -> require` edge or nothing. Module-scope `const m =
  require("./m")`, `const { a, b: c } = require("./m")`, `const c =
  require("./m").b`, and `import m = require("./m")` bind like ES imports,
  so `m.a()`, `a()`, `c()`, and `m()` (for `module.exports = fn` or `export =
  fn`) resolve through the target's CommonJS or ES exports. Non-literal
  specifiers emit no edge, and `require` no longer gets `CALLS` edges.
- JavaScript / TypeScript imports through barrels resolve to the origin in
  more cases. A local re-export of an import (`import { a } from "./a";
  export { a as b }`, `export default importedName`) follows the import
  instead of pointing at the barrel (`barrel::a`). `export * as ns from
  "./m"` exports `m`'s module object, so `import { ns } from "./barrel";
  ns.f()` and `b.ns.f()` resolve to `m::f` (before, the statement was
  ignored). `export * from` follows ES semantics: explicit exports win,
  `default` is not re-exported, star sources contribute only what they
  export, and a name exported by two star sources is ambiguous and binds to
  neither (before, the first source's declaration won, exported or not).
  CommonJS exports in `.js` / `.jsx` / `.cjs` files (`module.exports = {
  a, b: fn }`, `module.exports.x =`, `exports.x =`) and TypeScript
  `export = main` feed the export index, so ES imports of such modules
  (`import { b } from "./cjs"`, `import m from "./cjs"; m.a()`) resolve to
  the declarations.
- JavaScript / TypeScript member calls bind only with evidence about the
  receiver. `this.repo.find()` resolves through the field's declared type
  (parameter properties such as `constructor(private repo: Repo)`, field
  annotations, `repo = new Repo()`, and JavaScript `this.repo = new Repo()`
  in the constructor), including classes and interfaces imported from other
  modules; typed parameters (`run(r: Repo)`), `new X().m()`, static calls
  (`Box.create()`), namespace imports (`fns.decl()`, `fns.api.get()`), and
  imported namespaces (`Outer.helper()`) resolve to the declaring module.
  Members inherited from a base (`this.helper()`, `super.m()`) resolve to the
  base's member with `MEDIUM` confidence, and `super(...)` is a `CALLS` edge
  to the base class (`call_kind: "super"`). Any other receiver keeps the bare
  member name with `receiver_unknown: true`: before, `res.json()` bound to an
  unrelated same-file `json`, a NestJS `this.users.findAll()` resolved to
  the calling `findAll` itself (a self-loop), and `this.repo.find()` could
  bind to the first same-file class declaring `find`.
- JavaScript / TypeScript declarations local to a function body (nested
  functions, `const handle = () => ...`, local classes, interfaces, type
  aliases, enums) are no longer nodes: their calls are attributed to the
  enclosing function, and calls of the locals themselves are not edges.
  Before, a nested function became a top-level node (`file::nested`), so
  the calls it made left the enclosing function's flow and same-named
  handlers of different components collided on one QN. An unparenthesized
  arrow parameter (`items.map(x => f(x))`) no longer produces a `Function x`.
  Class-level code — field initializers (`svc = new UserService()`),
  `static {}` blocks, and members without a static name — is attributed to
  the class instead of the file.
- JavaScript / TypeScript emit one node per qualified name. Function and
  method overloads collapse into the implementation (`overloads: n`,
  spanning the signatures), getter / setter pairs into one accessor
  (`member_role: "accessor"`, `accessors: ["get", "set"]`), and same-file
  declaration merging (`interface Repo` twice, `function f` +
  `namespace f`) into one node (`merged_declarations: n`). Before, the graph
  kept whichever duplicate was written last (the setter, the last overload
  signature, or the second interface body).
- `#private` methods and fields, string / number literal member names
  (`"quoted-name"() {}`, `42() {}`), and literal computed names
  (`["computed"]() {}`) are nodes, and `this.#privateMethod()` resolves.
  They had no node, so their calls were attributed to the file.
- TypeScript bodiless declarations that are not contracts —
  `declare function f(): T;`, function overload signatures, and methods of
  a `declare class` or class overload signatures — carry
  `declaration_only: true` instead of `is_abstract: true`. Interface method
  signatures and `abstract` members keep `is_abstract`.
- TypeScript `abstract class` and `declare abstract class` declarations are
  `Class` nodes (`type_role: "abstract_class"`, `is_abstract: true`), and
  their `abstract` methods and accessors are `Function` nodes marked
  `is_abstract`. Before, the class had no node, its concrete methods became
  top-level functions, `this.m()` inside them resolved to a same-named method
  of another class, and SAP undercounted abstractness. The first
  `dagayn update` after upgrading re-parses existing TypeScript files (see
  the extractor version stamp below), which drops the old top-level method
  names.
- JavaScript / TypeScript generator declarations (`function*`,
  `async function*`) and generator function expressions bound at module
  scope (`const g = function* () {}`) are `Function` nodes. They were
  skipped, so their calls were attributed to the file.
- Class and interface heritage is read per grammar. JavaScript
  `class Legacy extends Base` now emits `INHERITS` (the JavaScript grammar has
  no `extends_clause`); `extends ns.Base`, `implements Service<T>`,
  `implements ns.Marker`, and interface `extends A, B<T>` emit `INHERITS` /
  `IMPLEMENTS` (namespace-qualified bases resolve through the namespace
  import, with the original text in `extra.heritage_expression`); and a
  mixin base `extends Mixin(Base)` emits `INHERITS -> Base` plus
  `CALLS class -> Mixin` instead of file-sourced `CALLS` / `REFERENCES`.
  Bases of classes declared inside method bodies no longer leak onto the
  enclosing class.
- Relative JavaScript / TypeScript imports with dotted file names resolve.
  `./user.service`, `./hero.component`, and `./app.module` used to be probed
  as `./user.ts` (the `.service` segment was replaced as an extension), so
  Angular / NestJS style imports stayed raw strings and their symbols never
  resolved. Relative and tsconfig `paths` specifiers now share one probe:
  the path as written, `.js`/`.jsx`/`.mjs`/`.cjs` mapped to their TypeScript
  sources, then `.ts`, `.tsx`, `.d.ts`, `.js`, `.jsx`, `.mjs`, `.cjs`,
  `.mts`, `.cts`, `.vue` appended, then `index.*`. `.mts`, `.cts`, and
  `.cjs` modules are read for export lookups.
- JavaScript / TypeScript functions named `Test*`, `test_*`, `*_test`, or
  `*_spec` are `Test` nodes only inside test files. A component such as
  `TestimonialCard` in `Testimonial.tsx` was a `Test`, which hid it from
  dead-code and flow analysis and produced spurious `TESTED_BY` edges.
- JavaScript / TypeScript imports bind by module and exported name. An
  aliased import `import { decl as renamed }` resolved calls to the
  nonexistent `functions.ts::renamed`; it now resolves to
  `functions.ts::decl`. A default import `import Card from "./Button"`
  resolved to `Button.tsx::Card`; it now resolves to the module's default
  export (`Button.tsx::DefaultCard`, or `m::default` for an anonymous
  default), including `export default ident;` and
  `export { x as default }` (also in JavaScript, whose grammar spells
  `default` as a keyword token), and re-exports such as
  `export { default as defB } from "./b"` follow to `b`'s default-exported
  symbol. `import { default as X }` is a default import. A module with no default export still resolves by the local name
  for bundler interop. `ns.X` member bases and JSX `<ns.X />` resolve only
  through namespace or default imports, not through named imports.

- Security keywords in `review_priority_score` / `risk_score`, flow
  criticality, and `risk_index` now match on identifier-token starts instead of
  raw substrings. Names and qualified names split on separators, camelCase /
  PascalCase, acronyms, and digits, so `sign` no longer hits `design` or
  `assign` (or a `design/` directory), while `verify_signature`,
  `password_hash`, and `refreshTokens` still count. Look-alike tokens such as
  `hashmap` / `HashMap`, `signal`, and `author` are excluded explicitly.
  Keywords glued behind other letters (`oauth`, `mysql`, `unauthorized`) are a
  known miss unless another keyword token is present.
- When dependent-file expansion for an incremental update hits the
  500-file cap, the kept files are now deterministic: files fewer import hops
  from the changed files come first, then paths in sorted order. The cut was
  previously taken from an unordered set, so which dependents were re-parsed
  could change from run to run.
- Markdown code-span bridges that were resolved before implicit code spans
  were capped at MEDIUM 0.4 are now re-tiered by the next post-processing run.
  The resolver skipped any edge whose target was unchanged, so such bridges
  kept HIGH 0.8 (and counted as hard `describes_symbol` claims) until their
  Markdown file was re-parsed. It now also rewrites an edge whose stored
  confidence, tier, or metadata differ from the computed ones; those rewrites
  count as `markdown_artifact_refs_re_resolved`.
- Impact and review output now account for every `CROSS_ARTIFACT` bridge next
  to the changed nodes. A bridge outside the reportable tiers (`MEDIUM`,
  `UNKNOWN`) without Markdown code-span evidence was neither expanded as a
  claim nor listed in `low_confidence_bridges`, so it silently disappeared.
  Any bridge that is not a reportable claim is now a caveat; `MEDIUM` bridges
  still do not expand impact or flows.

- Terraform `REFERENCES` and `CALLS` edges now start from the block's
  qualified node (`infra/main.tf::resource.aws_s3_bucket.logs`) instead of its
  bare name (`resource.aws_s3_bucket.logs`). The bare source matched no node,
  so unresolved-endpoint demotion marked every Terraform reference and call
  edge `LOW` confidence, even between blocks of the same file.
- Terraform string and heredoc literals no longer produce `REFERENCES` edges.
  The whole quoted template was matched against the reference pattern, so
  values such as `"t3.micro"` or `"handler.zip"` became references to
  `resource.t3.micro` and `resource.handler.zip`. Only `${ ... }`
  interpolations are scanned now.
- Terraform references to blocks declared in another file of the same module
  resolve to that block. `var.region` in `main.tf` used to stay a bare target
  when `variable "region"` lived in `variables.tf`, because the parser only
  qualifies names defined in the file it parses. A new post-processing step
  binds bare Terraform `REFERENCES` targets to the unique Terraform node of
  that name in the same directory (`HIGH` confidence); ambiguous names and
  names declared only in other directories stay bare. The step reports
  `terraform_module_references_resolved`.
- The README Terraform block table (and its translations) lists `check`
  blocks as `Class` nodes, matching the parser since production `check`
  blocks stopped being classified as tests; it still said `Test`.

### Performance

- An incremental update no longer opens every file in the repository to decide
  its scope. The scope was the full parseable walk — two `stat` calls and an
  8 KiB read per file — paid on every edit hook even for a one-file change. It
  is now the VCS listing minus ignore patterns (matched in Rust, no file I/O);
  parseability is still checked for the changed paths, and repositories without
  a VCS listing keep the full walk.
- The file-scoped `embed` task the queue worker enqueues after an edit-triggered
  update no longer runs that incremental update a second time before
  embedding. Every edit on a graph with a local sidecar partition paid two git
  diffs and two scope resolutions; the follow-up task now goes straight to the
  embedding pass unless it coalesced with an `embed` from another source.
- Semantic search no longer reloads every vector after an unrelated graph
  write. The native matrix cache was keyed on the `graph.db`/WAL mtime, so each
  edit-hook update made the next search re-read and re-normalize the whole
  provider partition (~49 MB for 12k BGE-M3 vectors). Triggers now maintain an
  `embeddings_generation` counter; a moved mtime with an unchanged generation
  reuses the matrix, and a real change drops the old matrix before loading the
  new one so the two are no longer resident together.
- Bulk loads (full builds and large updates) keep `idx_nodes_file` and
  `idx_edges_file`. Every batch deletes and re-indexes its files by
  `file_path`, so dropping those two made each batch scan the whole `nodes`
  and `edges` tables — quadratic in the number of batches on a `dagayn build`
  over an existing graph. Each batch also stops deleting its FTS rows twice,
  and the FTS watermark (a full `count(*)` of the FTS table) is set once when
  the bulk load finishes instead of twice per batch.
- FTS indexing reads each source file once instead of once per node. The
  source excerpt for every node re-read and re-split its whole file, inside the
  write transaction, so a file with K symbols was read K times; nodes are now
  visited grouped by file and share one read. The excerpt also stops joining
  the full line range before truncating to 4096 characters. A full build of
  this repository (579 files, 12.8k nodes) drops from ~5.8 s to ~2.8 s.
- Rust-owned files are parsed on all cores. `store_rust_owned_files` and the
  incremental `store_changed_rust_owned_files` looped over each 500-file batch
  on one thread with one parser (the Python process pool only ever saw the few
  extensions Rust does not own). Batches now parse on the rayon pool with one
  parser per chunk, keeping input order, so the stored graph is identical;
  `RAYON_NUM_THREADS` caps the thread count. The full build above drops
  further to ~1.8 s.
- Affected-flow detection checks stale flows with one reverse search instead of
  one forward search per flow. Each stale flow (one whose stored path names a
  deleted node) ran its own 15-hop breadth-first search over the whole call
  graph, so the cost grew with the number of stale flows times the graph size.
  The nodes that can reach the change are now computed once from the changed
  side, and each stale flow is a set lookup.
- Impact radius expands each node once. The recursive CTE deduplicated
  `(node, depth)` pairs, so a node reached at several depths was expanded again
  for each, and the whole CTE ran twice (count, then page). A level-by-level
  expansion into a node-keyed temp table keeps each node's shortest depth and
  serves both. On this repository the traversal for 40 sampled files takes
  0.15 s instead of 0.39 s at depth 2, and 0.67 s instead of 1.79 s at depth 3,
  with identical results.
- Schema v17 drops four indexes another index already covers:
  `idx_edges_source` and `idx_edges_target` (prefixes of the `_kind`
  composites), `idx_nodes_qualified` (duplicate of the `UNIQUE` constraint's
  index), and `idx_edges_composite` (used only by `upsert_edge`, whose lookup
  `idx_edges_source_kind` serves). Every edge insert maintained all four. A
  vacuumed graph of this repository shrinks from 96.1 MB to 74.8 MB; query plans
  switch to the remaining indexes.
- Semantic search health no longer scans the embeddings table on every query.
  Counting vectors of the query's dimension filters on `length(vector)`, which
  no index covers, so each search read the whole table (~12 ms for 12k BGE-M3
  vectors). The count is now memoized per embeddings generation. With a `kind`
  filter, the search also runs the vector arm once, sized for the widest pass,
  instead of once per widening pass.
- An incremental `build_or_update_graph` runs `git diff` and `git status` once
  instead of twice: the change list it resolves to count affected communities
  is handed to `incremental_update`, which used to resolve it again. Filtering
  removed paths down to indexed files also queries just those paths instead of
  loading every file's metadata.
- A queue retry no longer stalls the worker. The backoff before a failed task's
  retry (up to 10 s) was a `sleep` on the single worker lane, so an
  edit-triggered update queued meanwhile waited it out too. The retry is now
  requeued with a `not_before` time, other tasks are claimed in the meantime,
  and the worker still stays alive until the retry is due.

### Documentation

- The `rrf_merge` docstring no longer claims that result order is invariant
  under any positive `k`. That holds only for a single list. When FTS and
  embedding results are fused, a smaller `k` favours items at the top of one
  arm and a larger `k` favours items that both arms return, so `k=10` can
  order results differently from the textbook 60.
- `docs/ARCHITECTURE.md` no longer says hybrid search runs its two arms in
  parallel. `hybrid_search` runs the FTS arm, then the embedding arm, and the
  fallback chain (`hybrid` → `fts_only` → `embedding_only` →
  `keyword_fallback`) is now described by which arms returned hits.
- `docs/CROSS-ARTIFACT-EDGES-WIP.md` no longer says resolved Markdown code
  spans become `HIGH` 0.8. A uniquely resolved code span is `MEDIUM` 0.4 and
  is reported as an impact caveat; unmatched or ambiguous code spans are
  deleted. Explicit `dagayn:` directives with a path or section target are
  `HIGH`, and bare-symbol directives resolve to `HIGH` or stay `LOW`. A new
  section states the claim/caveat rule impact radius uses: a bridge expands
  impact only at `EXACT`/`HIGH`/`EXTRACTED` with no `<unresolved:` endpoint.
- `docs/SAP-METRICS.md` no longer says the package scope is the Python
  importable package root or the Java declared package, or that the edge set
  is fixed. SAP scopes are the parent directory for every language, and
  `dependency_profile` selects the edge set (`strict_static` by default;
  `implementation`, `infra_dataflow`, and `artifact_trace` add `CALLS`,
  `REFERENCES`, and reportable `CROSS_ARTIFACT`). The spec now lists which
  type roles count toward `Nt`/`Na` per language (for example Rust and Go
  structs and enums are excluded) and when a scope is SAP-inapplicable.
- `docs/SESSION-GRAPH-FRESHNESS.md` no longer says a rewritten file always
  moves its mtime. The freshness check hashes only files whose mtime changed,
  so a rewrite that keeps the stored mtime (`cp -p`, `rsync -a`, `tar x`, or
  two writes in one coarse timestamp tick) can be reported as fresh. The
  known gap is now documented with its workarounds: `dagayn update` for files
  git reports, `touch`, or `dagayn build`. The spec also notes that the
  uncapped verification still skips files whose mtime is unchanged.
- `docs/TYPESCRIPT-EXTRACTION.md` specifies the TypeScript / JavaScript
  extraction model: node kinds and `extra` roles, qualified names with owner
  paths, anonymous `default` exports, object-literal containers and
  `pkg::symbol` targets, edge semantics, import and module-path resolution,
  and a per-construct coverage matrix. Linked from `docs/INDEX.md` and
  `docs/SCHEMA.md`.

### Testing

- `tests/test_embeddings.py` pins score parity, not only ranking parity,
  between the native Rust `embedding_search`, the numpy matmul path, and the
  pure-Python cosine loop: 300 seeded random 64-dimension vectors must score
  within `1e-5` on a full scan and on a top-k cut.
- TypeScript / TSX and JavaScript parity fixtures
  (`tests/fixtures/parity/typescript`, `tests/fixtures/parity/javascript`)
  with snapshots that hold one node / edge per line
  (`tools/parity_export.py --entity-lines`), so extractor changes are
  reviewed as snapshot diffs.

## 4.15.0 — 2026-09-25

### Fixes

- Pruning after an update no longer fails with `FOREIGN KEY constraint failed`
  once a community that has a summary loses all its members. Deleting the
  emptied community left its `community_summaries` row pointing at it, so every
  `postprocess=minimal` update (edit hooks, `--skip-flows`, worktree catch-up)
  aborted the orphan sweep: emptied communities stayed listed and stale
  `risk_index` rows were never removed.

### Dependencies

- `fastmcp` is capped at `<5`, and the lock moves to fastmcp 4.0.9 (mcp
  2.2.0). `uv tool install dagayn` already resolved fastmcp 4 while CI tested
  3.2.4; the test suite now runs against the version installs get.

### Features

- Git-backed jj workspaces (`jj workspace add`, `track` in `vcs-mode=jj`) are
  graph roots. A workspace nested under the main checkout has no `.git`, so it
  used to resolve to the main checkout and report that graph as fresh while
  its own edits were never indexed. dagayn now stops the root walk at the
  workspace, takes `@-` as HEAD, `@-..@` as the working-tree change, and the
  tree of `@` as the file set, and seeds the workspace graph from the main
  checkout like a linked git worktree. Hook scripts narrow the git toplevel to
  a nested `jj workspace root`. A workspace jj cannot read — stale after
  another workspace rewrote its commit — stops `build` / `update` with jj's
  reason and a `jj workspace update-stale` hint, and its graph reports
  `commit_drift`, instead of being indexed as zero files.

## 4.14.0 — 2026-09-07

### Features

- `query_graph_tool(pattern="source_of")` returns the live worktree span for one
  chosen node so agents do not re-read the whole file after a search hit. The
  slice is capped at 4,000 characters and reports `truncated` / `source_stale`
  when the graph span or file hash is no longer authoritative. Minimal search
  and query results keep `qualified_name` plus line spans so a follow-up Read
  can stay tight when `source_of` is not enough. Packaged agent skills now
  fetch a located node with `source_of` before opening the file.

- Marimo notebooks are graph inputs. Python `.py` notebooks are detected from
  `import marimo` plus `@app.cell` / `@app.function` / `@app.class_definition` /
  `with app.setup`. Markdown `.md` notebooks are detected from `marimo-version`
  frontmatter or fenced cells whose info string contains `python`, `sql`, or
  `marimo` in braces (`python {.marimo}`, `sql {.marimo}`). Cells are unwrapped
  (`mo.md` skipped, `mo.sql` and markdown SQL fences yield table imports) with
  `notebook_format: "marimo"`. Named cells keep `cell_name`; unparsable
  `app._unparsable_cell` bodies are recovered; cell refs/defs become
  `DEPENDS_ON`. `import foo as bar` also records an `IMPORTS_FROM` edge to
  `foo`, so the usual `import marimo as mo` cell is visible in the graph.

## 4.13.0 — 2026-08-30

### Features

- Native FTS indexes Japanese with Lindera IPADIC morphemes (plus base forms)
  and overlapping CJK bigrams, then queries with content morphemes only. Inflected
  queries such as `検索する` AND-match `検索を行う` instead of missing or falling
  through to OR. CJK symbol names also land in `identifier_tokens`. Quality
  gates run on the mixed fixture `tests/fixtures/japanese_search/` (Markdown +
  Python + Terraform), not a 7-node inline corpus.
- Tree-sitter TypeScript, Python, Rust, and C# extractors bind constructor and
  local types (`const store = new Store()`, `var repo = new Repo()`) plus
  `self` / `this` / `base`, so member CALLS such as `store.find()` attach to
  the implementation type instead of the first same-named trait, interface, or
  Protocol method.
- C# graphs also record interface/`abstract` methods as `is_abstract`,
  `[Fact]` / `[Test]` / `[TestMethod]` as Test nodes with `TESTED_BY`,
  `using Alias = Type` as a type alias, nested-type `CONTAINS` from the outer
  class, indexers, and `// dagayn:` directives.

### Changed

- Phase 4 of the Rust core migration: the Python graph engine, flow tracer,
  community detector, FTS rebuild, post-process steps, and schema migrations
  are gone. `from dagayn.graph import GraphStore` is the native store.
  `DAGAYN_BACKEND=python` raises. Hybrid search and manifest-bridge extraction
  stay in Python.
- `analyze_changes` assembles review guidance in Python on the native store.
  The coarse `analyze_changes_json` shortcut omitted unmapped files, heuristic
  test-gap evidence, and `coverage_confidence`.
- Parser nodes and edges carry `NodeKind` / `EdgeKind` instead of heap
  strings. The closed set now includes `Type`, `DocBody`, and `IMPLEMENTS`,
  matching the schema. SQLite and the Python store still see the same labels.
- Frozen collections use `Box<[T]>` (flow paths, community members, language
  lists, Brandes adjacency). Flow tracing shares each `GraphNode` via `Arc`
  across the qualified-name and id indexes instead of cloning the record
  twice.
- Parser `file_path` is a shared `FilePath` (`Arc<str>`). Every node and edge
  from one file clones the same handle; SQLite and Python still see a string.
- The Rust workspace targets 1.95.0 and edition 2024.

## 4.12.0 — 2026-08-29

### Features

- Bare-name call resolution understands namespaces. A C# `using` or a PHP `use`
  names a namespace rather than a file, so no file-to-file `IMPORTS_FROM` edge
  ever exists, and two files in one namespace need no import statement at all —
  the resolver had no evidence they could see each other. Parsers now record the
  namespaces a file declares (C# `namespace` including the file-scoped form,
  Java/Kotlin/Scala `package`, PHP `namespace`, Elixir `defmodule`, Julia
  `module`) on its `File` node, and a file is visible when it shares a declared
  namespace or declares one the caller imports. Held as per-file maps rather
  than an expanded file-to-file product, since a namespace with N files would
  otherwise cost N² entries. Both backends implement the same rule.
- A symbol is also visible through the file that declares its class. A C++
  method is defined in a `.cpp` nobody includes, while callers include only the
  header declaring the class, so file-level visibility alone could never resolve
  it.
- Include and URI imports resolve to repo-relative files. C/C++/Objective-C
  `#include` searches the including directory and its ancestors plus a parallel
  `include/` tree, resolving only to files that exist — `<vector>` keeps its
  literal name. Dart resolves relative URIs, and `package:X/...` only when the
  nearest `pubspec.yaml` declares `X`. Julia resolves `include("f.jl")` relative
  to the including file.

### Fixes

- C# methods whose return type is a user-defined type were indexed under the
  return type instead of the declared method name, because the name came from
  the first direct `identifier` child and tree-sitter-c-sharp represents such a
  return type as a plain `identifier`. `callers_of` then reported no callers and
  dead-code analysis produced false positives. Declaration names now come from
  the `name` field. See #154.
- C# `Factory.Method(...)` and `new Type(...)` produced no `CALLS` edge at all,
  so those relationships were absent rather than merely mis-targeted.
- C++ class and struct member functions were missing from the graph entirely: a
  member's declarator name is a `field_identifier`, and an out-of-line
  definition's is a `qualified_identifier`, neither of which is an `identifier`.
  Names now follow the `declarator` field chain, and an out-of-line definition
  is attributed to the class its scope names.
- Java `Broker.build(t)` targeted the receiver class rather than `build`, since
  `method_invocation` puts the receiver first.
- Dart attributed every call in a method body to the file, because a Dart body
  is a sibling of its signature rather than a child. Function nodes also spanned
  only the signature line and now cover the body.
- PHP static calls carried a `Class::method` target, which bare-name resolution
  treats as already-qualified and could never bind to a node. The
  `Class::method` form is kept only as cross-artifact bridge evidence.
- Import targets that kept the whole statement, matching nothing: Kotlin
  `import java.util.UUID`, Swift `import Foundation`, Objective-C
  `#import "Logger.h"`, PHP `use Exception;`. PHP group form
  (`use A\B\{One, Two};`) expands per clause and drops an `as` alias.
- C# `abstract` was only detected when it was the first modifier, so
  `public abstract class` was recorded as a plain class.

### Internal

- `NamespaceVisibility` became `SymbolVisibility`, carrying the class-name to
  declaring-file index alongside the namespace maps. The Rust store exposes it
  as `symbol_visibility_by_file` for query-time resolution.

## 4.11.0 — 2026-08-28

### Features

- The native `GraphStore` implements the full public method surface of the
  Python one, so a tool can hold either backend without probing for `_conn` or
  for a method's existence. The 28 methods that were missing are now in
  `dagayn-graph` and bound in `dagayn-py`: node and edge lookups, subgraph
  extraction, FTS5 and LIKE search, impact radius with `CROSS_ARTIFACT` bridge
  classification, community and flow lookups, single-row upserts, and
  derived-table maintenance. Two behaviours differ by design and are documented
  at their definitions: there is no NetworkX arm for `get_impact_radius`
  (`CRG_BFS_ENGINE=networkx` applies to the Python store only, and both engines
  agree), and native `fts_query` segments Japanese with the same Rust bigram
  splitter the Rust index path writes with. See
  `docs/RUST-CORE-MIGRATION-WIP.md`.

### Fixes

- `refactor_tool` failed outright under the default Rust backend, because every
  mode read through Python-only store APIs: `dead_code` on `store._conn`,
  `suggest` on `get_communities_list`, `rename` on `search_nodes`. All three
  work natively now, so `DAGAYN_BACKEND=python` is no longer needed as a
  workaround. See #153.
- `semantic_search_nodes_tool` failed under the Rust backend for the same
  reason, on `fts_index_health(store._conn)`. FTS index health and the
  embeddable-node count are store methods on both backends now.
- The native store's `db_path` returned a `str` where the Python one returns a
  `Path`, so embedding search could not `stat()` the file and semantic ranking
  silently contributed nothing.
- Native `remove_files_data` never deleted `flow_memberships`. Node ids are
  autoincremented, so every re-parse left rows pointing at ids that never come
  back, and `prune_orphaned_graph_structures` kept re-doing the cleanup the
  Python path had already done in place.
- Native `GraphNode` carried no `signature`, so nodes materialized by the Rust
  backend always reported `None` regardless of what post-processing had
  persisted.

### Internal

- `refactor/dead_code.py` no longer issues raw `store._conn` SQL. The queries
  it needed (`get_edges_by_kind`, `count_nodes_by_name`,
  `get_edges_by_sources`/`_targets`/`_target_names`,
  `get_nodes_by_parent_and_name`, `has_edge_to_target`) are store methods
  present on both backends.
- `prune_orphaned_graph_structures` is orchestrated from `dagayn-postproc`
  rather than `dagayn-graph`, because its `communities` step needs the Leiden
  cohesion code that `dagayn-graph` cannot depend on.

### Testing

- `tests/test_rust_graph_store_parity.py` asserts both halves of the contract:
  that no public Python `GraphStore` method is missing natively, and that the
  two backends return equal results for one graph built through each. The three
  `db_path`/`flow_memberships`/`fts_index_health` fixes above were found by it.
- Rust unit tests cover `CROSS_ARTIFACT` bridge classification directly, where
  the rules are subtle: `MEDIUM` is neither a reportable claim nor a caveat on
  its own, but the same edge *is* a caveat when it carries resolved implicit
  Markdown code-span evidence. Each expectation was cross-checked against
  `dagayn.cross_artifact`.

## 4.10.5 — 2026-08-24

### Changed

- MCP `get_minimal_context_tool` no longer waits for `session_prepare`. When
  the graph is empty or HEAD-drifted it enqueues a single background prepare
  and returns the current `sync` plus `repair`/`prepare` queued state. Call
  `ensure_graph_tool` to wait. Hook `session prepare` now skip-when-busy like
  `dagayn update`. Shared-to-exclusive flock upgrades release then wait with
  a timeout instead of blocking forever; native store `close` always unbinds
  the read lock (via a proxy when PyO3 cannot patch `close`).

## 4.10.4 — 2026-08-23

### Changed

- Incremental post-process no longer rebuilds the whole FTS index. Changed
  files call `sync_fts_for_file_paths`; a missing `nodes_fts` table still
  falls back to a full rebuild. Brandes betweenness now uses a dense integer
  graph, generation-stamped BFS, and `min(500, max(64, ceil(5√V)))` sampling
  above 5000 nodes. Centrality community ids are loaded in one batch; dirty
  updates recompute only changed communities plus neighbors. Leiden oversized
  splits partition edges in `O(E)`, incremental Leiden replaces the dirty
  region instead of the whole partition, flow criticality refresh queries only
  dirty flow ids, bare-name resolution uses a name index, and manifest
  extraction is skipped when no manifest files changed. Incremental community,
  centrality, and flow post-process now build those subgraphs in SQLite from
  the dirty set instead of materializing every node and edge first; a region
  larger than 50% of non-file nodes still falls back to a full snapshot.
- Drop unused Python and Rust dependency declarations. The core install no
  longer pins `mcp` (FastMCP already requires `mcp>=1.24,<2`), the empty
  `communities` / `enrichment` / `wiki` extras and `pytest-asyncio` are gone,
  and the unused `anyhow` workspace crate is gone. `dagayn[google-embeddings]`
  now installs `google-genai`, which is the SDK `from google import genai`
  actually imports.
- Local embedding refresh no longer starts the sidecar on every incomplete
  coverage report. Session prepare and MCP first-tool inline the pass only
  when the index is empty or missing coverage is at least 5%
  (`DAGAYN_EMBED_INLINE_MISSING_RATIO`); smaller holes are queued. After a
  structure-only edit-hook update, a file-scoped `embed` task hash-skips just
  the changed and dependent files so comment-only edits (material `text_hash`
  changes with `complete` coverage) catch up without a whole-corpus scan. The
  queued pass infers the stored sidecar preset (BGE-M3 vs Qwen) so a Qwen
  graph does not spawn the BGE-M3 default. Sidecar inference now strips the
  `#text=` partition suffix so stored keys match `dagayn serve`.

### Fixes

- User-level `dagayn serve` no longer freezes the first resolved repository
  into every later MCP tool call. An omitted `--repo` is resolved per call
  from IDE workspace hints; two or more unrelated hints with `cwd` inside
  none of them are an error instead of ranking graphs by mtime. Project-level
  Cursor MCP config now sets `cwd` to `${workspaceFolder}` so that process
  starts in the repo, while the user-level `~/.cursor/mcp.json` copy still
  omits `cwd`/`--repo` (that variable is the folder containing the user
  config, not the open project).

## 4.10.3 — 2026-08-19

### Fixes

- `dagayn build --force-full-build` no longer deletes the graph it cannot
  replace. The delete ran before anything took the write lock, so when the lock
  turned out to be held the rebuild failed to acquire it and the old graph was
  already gone — one repository lost a 21 GB graph this way to a holder that had
  owned the lock for 26 hours. The delete now happens under the write lock and is
  skipped, naming the holding pid, when the lock cannot be taken. The lock is
  released again before the build, because holding it across the whole command
  would keep it held through the embedding pass too (the acquisition is
  reentrant, so the pass's own release would not free it) and lock out every
  reader for the duration.
- `dagayn session prepare` can no longer run without limit. Its
  `--budget-seconds` was only consulted between phases, to decide whether to
  start the next one, and could not interrupt a phase already running: one run
  took ~5 minutes against a 45 s budget, and another held the graph's exclusive
  lock for 26 hours (21.5 h of CPU) — the stall every MCP tool call on that graph
  was queued behind. The CLI now arms the same hard watchdog `dagayn update`
  uses. The hard stop is 4× the advisory budget rather than the budget itself,
  because killing at the budget would kill a phase that needs slightly longer on
  every session start and the graph would never converge. `--budget-seconds 0`
  stays unbounded, and the MCP path is never killed this way.
- A `dagayn build` that failed now exits non-zero. Reporting `0 files, 0 nodes`
  and exiting 0 made a build that never ran indistinguishable from an empty
  repository.
- Git worktrees checked out inside a repository (`.worktrees/`,
  `.claude/worktrees/`) are no longer indexed. A worktree is another checkout of
  the same history, so indexing them multiplies the graph by the worktree count:
  one real graph held 1,651,932 nodes across 122,121 files, of which 98.2 %
  (1,621,706 nodes / 39 worktrees) were duplicates of the 45,432 nodes the
  repository itself contributes. `git ls-files --others` stops at the
  nested-repo boundary and reports the directory, which the `is_file()` checks
  already drop — but the directory-walk fallback used when git returns nothing
  has no such boundary, and nothing prunes what an earlier version indexed that
  way.

### Performance

- A sliced embedding pass now scans the corpus once instead of once per slice.
  Deciding what still needs embedding requires the graph store and costs ~8 s on
  a 42k-node graph, while a slice embeds for 4 s — so two thirds of every pass
  was spent re-deriving work it had already derived. The scan now produces a
  `(qualified_name, text, text_hash)` work list and the write half runs with no
  graph store open at all. Measured on that graph, one 420 s queue pass went from
  6 slices / ~390 nodes to **85 slices / 4,801 nodes**, with per-slice wall time
  down from 12.2 s to 4.1 s against a 4 s budget. The work list is held in memory
  for the pass (~20 MB for 42k nodes), which is the cost of not re-scanning.

### Internal

- The embedding pass logs each slice's wall time and each scan's candidate count
  at INFO. On a large graph the per-slice rescan, not the embedding, is what
  dominates a sliced pass, and that was not visible from the outside.

## 4.10.2 — 2026-08-19

### Fixes

- MCP tool calls no longer go silent for two minutes when a build owns the
  graph. The tool entry point kept the writer's 120 s budget while waiting for
  the shared lock, so a call that collided with a build or an embedding pass
  hung and then failed anyway. Readers opened for a tool call now wait
  `DAGAYN_READ_LOCK_TIMEOUT` (default 10 s) and report which pid is writing and
  how to wait longer. Batch readers (`detect-changes`, enrichment) keep the long
  budget, because for them waiting is the useful behaviour. A reader still holds
  the shared lock for as long as its connection is open — that invariant is what
  keeps a writer's WAL checkpoint from tearing `sqlite_master`.
- Two read-only tool calls on one graph now overlap inside a single process.
  The per-path thread lock was an `RLock`, so a long-lived `dagayn serve`
  serialized every call on the same graph even though the flock they take is
  shared and two separate processes read in parallel; with the interactive read
  timeout above, a slow call made its neighbour fail rather than queue. The lock
  is now a reader/writer lock that serves waiters in arrival order — mode
  preference in either direction starves the other side, so FIFO keeps the queue
  worker's update from being shut out by a busy MCP server. Readers and a writer
  inside one process still never overlap, which is what keeps the single flock
  handle from being held in two modes at once.
- The embedding pass no longer holds the graph's exclusive lock while the local
  embedding sidecar starts and loads its model (up to `--local-embedding-timeout`
  seconds, 300 by default) — that time touches no sqlite, but every reader was
  locked out for it. The structural build now hands the lock back before the
  embedding pass, and the pass takes it again around its database work; the
  orphaned-embedding prune takes its own.
- The embedding pass now runs as a series of time-bounded slices, taking the
  graph lock once per slice instead of once for the whole corpus. Measured on a
  710-node repository the pass held the lock for 22 s straight, and 2 of 6
  concurrent MCP-style reads failed on the 10 s reader timeout; a slice is
  capped at 4 s (`DAGAYN_EMBED_SLICE_SECONDS`, 0 restores one-shot behaviour),
  so a reader or a queued update waits for one slice. Each provider batch was
  already persisted, so slicing adds no new resumption risk; the whole-corpus
  orphan and retired-partition sweeps still run once per pass. Re-measured on
  the same repository: 167 of 167 reads succeeded, the longest waiting one slice
  (4.6 s), and the pass itself took 20.7 s against 21.1 s unsliced — the slice
  overhead was inside the noise. Waiters poll for the file lock rather than
  queuing on it, so the pass also stays out of the lock briefly between slices
  and the poll interval is capped at 0.1 s; without that, releasing and
  instantly re-taking the lock handed over to nobody and reads still failed.
- An embedding run too large for one queue budget now finishes instead of dying.
  At the measured ~32 nodes/s the 600 s `embed` budget covers roughly 19,000
  nodes, and anything beyond that was killed by the watchdog on every attempt
  until the task was parked `dead` with embeddings permanently incomplete. A
  queued `embed` now stops at a slice boundary once it has spent 70 % of the
  budget and queues a follow-up for the rest, carrying the sidecar settings over
  so the model is not reloaded. A pass that reports leftovers without embedding
  anything does not re-queue, because it would otherwise spin forever on input
  the provider keeps rejecting.
- A hook-triggered `dagayn update` no longer waits out a concurrent writer's
  whole budget while resolving its diff base, then skips anyway. The CLI peeked
  `git_head_sha` under the shared lock's full 120 s timeout before reaching the
  non-blocking write lock, so an update fired while a build or an embedding pass
  owned the graph hung the editor for up to two minutes. The base peek is now
  non-blocking for hook runs (it prints that it is skipping and returns);
  manual updates still wait. The queue worker's stored-`base` peek is bounded by
  `DAGAYN_READ_LOCK_TIMEOUT` instead of the writer's budget.

## 4.10.1 — 2026-08-18

### Fixes

- The queue worker no longer imports dagayn from the hook's working directory.
  `python -m` prepends the cwd to `sys.path`, so a hook firing inside a
  checkout that ships a `dagayn/` package (dagayn's own repository, most
  obviously) made the worker load that source tree along with any stale
  compiled `_core` beside it, and the task failed with a confusing
  "Rust post-processing requires dagayn._core support" error. The worker is
  now spawned with `-P` and inherits the caller's own import location via
  `PYTHONPATH`, so an uninstalled source checkout keeps working too.

## 4.10.0 — 2026-08-18

### Features

- Edit-triggered hooks enqueue a structure-only update on a per-repository
  SQLite task queue (`dagayn queue add` / `run` / `status` / `clear`) instead of
  spawning their own `dagayn update`. A burst of edits coalesces into one task
  drained by a single detached worker, so the graph no longer re-diffs per
  keystroke batch, and the last edit of a burst is no longer lost to a skipped
  overlapping run. See `docs/COMMANDS.md`.

### Performance

- Tool latency cut by sharing one `GraphSnapshot` across sub-analyses,
  persisting code-scope hub/bridge scores so `artifact_scope=code` queries skip
  the betweenness recompute, and batching coverage scans instead of issuing
  N+1 queries per changed function: `architecture_overview` 3.4s → 0.77s,
  `review_changes` 2.8s → 1.5s, `get_minimal_context` 65s → 0.87s on large
  diffs.

### Fixes

- Hook-triggered updates can no longer run away. On a 153k-file monorepo one
  could burn CPU for over an hour and grow the WAL to 9.1GB against a 514MB
  graph, because neither Claude Code's hook timeout nor Cursor's detached
  `afterFileEdit` kills dagayn itself. Hook updates now self-terminate after a
  budget (120s by default, `--budget-seconds` to override), `journal_size_limit`
  is set on every writing connection, the `PostToolUse` matcher no longer fires
  on `Bash`, and `.dagayn/hook-skip` opts out of hook-triggered updates.
- Config files (`~/.cursor/hooks.json`, `settings.json`, generated hook
  scripts) are written atomically, so a concurrent editor write can no longer
  leave them as invalid JSON. Externally managed read-only files and symlinks
  (nix/home-manager) are refused instead of replaced.
- The per-edit hook path no longer generates embeddings; the session-start hook
  refreshes them instead.
- The hook task queue no longer loses the tail of an edit burst: `enqueue`
  now looks up its pending twin and writes inside one `BEGIN IMMEDIATE`
  transaction, so it serializes against `claim`. Previously the twin could be
  claimed between the two statements, the new work was folded into a task the
  worker had already read, and it vanished when that task completed.
- The queue worker recovers tasks left `running` by a worker that died
  mid-execution (budget watchdog `os._exit`, crash, `SIGKILL`). Such rows were
  invisible to `claim` and stayed in the queue forever, permanently skewing
  `dagayn queue status`. Tasks whose attempts are already spent are parked
  `dead` instead of requeued.
- The queue worker's idle poll no longer takes the queue write lock: it asks a
  plain read whether anything is pending first, instead of opening
  `BEGIN IMMEDIATE` ~120 times per idle minute and making `queue add` wait
  behind an empty poll.
- Task kinds carry a default priority (`update` 10, `embed`/`postprocess` 0),
  so an edit-triggered update is claimed ahead of an `embed` that was queued
  before it. `--priority` still overrides it. A running task is still not
  preempted.
- Failed tasks now back off before the retry (1s per attempt spent, capped at
  10s) instead of re-running three times back to back.
- `task_log` is trimmed to its last 200 rows as it is written, so a long
  session cannot grow the queue database without bound.
- Queue timestamps carry their UTC offset, which offset-naive local time did
  not — it was ambiguous across a DST fold and not comparable between
  machines.
- Removed `TaskQueue.pending_kinds()`, which no production code called.
- pyrefly reports no errors for the project again; the type-check job was red.

### Internal

- Container payloads that were `dict[str, Any]` now carry real types (#150),
  and post-processing, build, and change-analysis results are typed models.
- Oversized modules are split and the `tools`/`refactor` import cycle is
  broken (#148).
- Agent instructions document the dagayn MCP tools.

## 4.9.0 — 2026-08-16

### Features

- Rust file discovery now indexes compound Terraform extensions
  (`.tftest.hcl`, `.tfcomponent.hcl`, `.tfdeploy.hcl`, `.tfquery.hcl`) so the
  default backend stops dropping them from full builds and stops deleting their
  nodes on incremental updates. See: #135
- Terraform JSON syntax (`.tf.json` / `.tfvars.json`) is now detected and
  parsed on both backends: resource/data/module/variable/output/check blocks
  are extracted directly from the JSON document, and tfvars files keep a File
  node. See: #138
- Notebooks with non-python/r kernels (Julia, Scala, SQL, Databricks) keep a
  File node instead of vanishing from the graph. See: #137

### Fixes

- MCP tools recover from `SQLITE_CORRUPT` (`database disk image is malformed`)
  by closing leaked graph connections and retrying once. Idle `GraphStore.close()`
  now issues `PRAGMA wal_checkpoint(PASSIVE)` so a long-lived `dagayn serve`
  does not keep leftover WAL generations. See `docs/TROUBLESHOOTING.md`.
- Production Terraform `check` blocks are no longer classified as tests
  (`is_test`), so plan/apply health checks stay in review and gap analysis.
  See: #136
- FTS keyword search folds case in Python for non-ASCII identifiers
  (Greek/Cyrillic uppercase no longer fails the LIKE fallback) and Hangul text
  is bigram-segmented like CJK; qualified_name/file_path are bigrammed too.
  See: #139
- `dagayn-vscode` watch mode no longer dies after 60 s: the watcher is spawned
  without a timeout, tracked, and killed on extension deactivate. See: #141
- `dagayn-vscode` can now be packaged as a VSIX under pnpm: a staging script
  installs production deps with npm (vsce requires `npm list`) and bundles the
  better-sqlite3 native module pinned to VS Code's Node 22 ABI. CI validates
  the package. See: #142
- `dagayn-vscode` settings are wired: `dagayn.graphTheme` and
  `dagayn.graph.defaultEdges` apply to the symbol graph webview, and
  `dagayn.treeView.show*` filters the tree view. See: #143
- `dagayn-vscode` registers an editor hover provider so symbol docstrings are
  shown on hover as the README advertises. See: #144
- `dagayn-vscode` backend onboarding now runs on activate and installs the
  fork from GitHub (not PyPI); the embed-failure hint no longer names the
  nonexistent `dagayn[embeddings]` extra. See: #145
- `dagayn-vscode` `buildGraph({fullRebuild})` passes `--force-full-build`
  instead of the nonexistent `--full`. See: #146
- `dagayn-vscode` webview (`src/webview/graph.ts`) is now covered by TypeScript
  checking via a dedicated `tsconfig.webview.json`. See: #147
- Dispatcher-wrapped MCP tools (`review_tool`, `flow_tool`,
  `architecture_analysis_tool`) no longer crash with a pydantic
  `DispatcherOkResponse` validation error when their subtool returns a
  structured error envelope: `review_tool(mode="changes")` in a single-commit
  repository (no `HEAD~1` diff base) now reports `status: "error"` with the
  `diff_base_unreachable` reason code and actionable guidance instead of
  failing. `refactor_tool(mode="rename")` apply guidance now states that
  `refactor_id` is session-scoped (apply within the same `dagayn serve` MCP
  session).

### Documentation

- `docs/PERFORMANCE-IMPROVEMENTS-WIP.md` status markers updated: shipped items
  (§4.6 target-name index, §4.7 mtime skip, §4.8 caches, §3.1 mcp_latency)
  are no longer marked "not yet implemented", and the nonexistent
  `dagayn update --post` flag reference was corrected. See: #140

## 4.8.4 — 2026-08-15

### Changed

- Pre-push pytest runs tests related to the files being pushed instead of the
  full suite, so `git push` stays a local gate without waiting on CI's job.

### Fixes

- Default Rust-backend `--force-full-build` no longer corrupts `sqlite_master`
  during postprocess (`malformed database schema (<community-name>)`). CLI
  `build` / `update` / `postprocess` no longer hold a second GraphStore while
  the backend writes. Postprocess and query stay on the open store's connection
  (Rust methods instead of a sidecar Python GraphStore). Local embeddings and
  orphan-vector prune run only after that store is closed. WAL connections
  disable `mmap_size` so a checkpoint cannot tear schema pages. `run_postprocess`
  takes the same exclusive `graph_write_lock` as build/update. MCP queries and
  CLI reads (`status`, `wiki`, `detect-changes`), hook enrich, and
  cross-repo search take a shared `graph_read_lock` on the same lock file, so a
  reader waits for a writer and a writer waits for in-flight reads. Nested
  schema migration during a read upgrades the shared flock in one blocking
  `LOCK_EX` (non-blocking upgrade deadlocked against the process's own lock).
  Idle MCP no longer keeps a leftover GraphStore connection open between tool
  calls.
- Graph bootstrap refuses roots that are not a git/svn repository. MCP
  auto-prepare can resolve the root to a non-repo directory (e.g. `$HOME`
  when Cursor spawns the global server outside the project), where an empty
  leftover `.dagayn/graph.db` passed project-root validation and triggered a
  full build of the entire non-repo tree. `assess_graph_sync` now reports
  `vcs`; `needs_mcp_auto_prepare` and the `get_minimal_context` embedding
  trigger refuse `vcs == "none"`. `session_prepare` / `ensure_graph` return
  `reason="not_vcs_repo"` without touching `.dagayn/`, and sync payloads carry
  `vcs` so agents can tell a non-repo root apart from an unbuilt graph.

## 4.8.3 — 2026-08-14

### Fixes

- Local embedding probes refuse a server whose `/v1/models` catalog (or
  embeddings `model` field) does not match the requested preset, instead of
  accepting any 1024-dim listener on the port. `bge-m3` defaults to port 18080
  and `low` to 18081. After a model switch, search stays on the new partition
  even when it has fewer rows (`degraded` / `partial_coverage`) and a completed
  embed run deletes retired provider partitions. See: #76, #71
- Stored flows are disclosed as CALLS reachable sets (`kind: reachable_set`),
  not ordered execution paths. `path` / `steps` / `members` are BFS visit
  order. Tracing caps at depth 15 and 512 members and records `truncated` /
  `truncation_reason` (`max_depth` or `max_nodes`). Schema v16 adds those
  columns. `flow_tool` marks truncated flows `degraded` and adds
  `truncated_flow` missingness. See: #113
- Full build, incremental update, and watch share git's indexable file set:
  tracked plus untracked, excluding gitignored. `.dagaynignore` remains an extra
  restriction. Untracked source is no longer dropped on the next `build`,
  newly-ignored files are pruned on `update`, and watch no longer indexes
  gitignored generated code. See: #83
- Path lookup no longer creates `.dagayn` as a side effect. `db_path_for` /
  `data_dir_for` are read-only; stale registry entries are reported as
  `stale_registry_entry` instead of resurrecting a deleted checkout. Project-root
  validation requires `.git`/`.svn` or a `.dagayn/graph.db`, so an empty
  `.dagayn` leftover cannot grant `repo_root` forever. See: #90, #127
- `repo_slug` identifies a checkout by inode (falling back to a case-folded
  path) so one repository maps to one graph on case-insensitive filesystems.
  Existing `CRG_DATA_DIR` subdirectories from the old path-hash slug are
  adopted. See: #87
- Default MCP prompts, tool docstrings, and next-step hints no longer name
  tools that are missing from the compact surface (`apply_refactor_tool`,
  `embed_graph_tool`, `list_graph_stats_tool`, `find_large_functions_tool`).
  Rename apply is `dagayn tool apply_refactor_tool`; suggestions are filtered
  through the active `--tools` / `CRG_TOOLS` allow-list. See: #107
- Incremental flow tracing recomputes stored criticality after each pass, so
  adding TESTED_BY coverage (a test file that is not on the flow path) lowers
  review ranking instead of leaving a stale score. See: #114

## 4.8.2 — 2026-08-10

### Fixes

- Structure-ready now means HEAD-aligned (`synced` or `dirty_worktree`); MCP
  `auto_prepare` no longer re-runs on every dirty worktree tool call, and
  `ensure_graph` guidance is limited to `empty` / `git_drift`.
- Session/worktree freshness guarantee tests require `status == "ok"` plus
  `is_structure_ready`, cover OpenCode wiring, `worktree sync`, `--from-hook`,
  seed-skip re-enter, serve-seed vs catch-up, and partial→retry.
- Cursor MCP install no longer pins `--repo` / `cwd` to a hardcoded path or an
  unexpanded `${workspaceFolder}` template. Shared `~/.cursor/mcp.json` is
  synced on install, and `dagayn serve` resolves the open workspace from
  Cursor's `WORKSPACE_FOLDER_PATHS` (preferring a folder that already has a
  `.dagayn` graph). Unexpanded IDE placeholders in `--repo` are ignored.

### Documentation

- Document session / worktree / Subagent graph-freshness use cases and the
  structure-ready contract in `docs/SESSION-GRAPH-FRESHNESS.md`, with
  guarantee tests in `tests/test_session_graph_freshness.py`.

## 4.8.1 — 2026-08-10

### Fixes

- Rust-default GraphStore can run manifest bridge postprocess: resolve
  `repo_root` without requiring Python-only helpers, and fall back to a
  short-lived Python SQL store when `_conn` is unavailable.

## 4.8.0 — 2026-08-10

### Features

- Phase 4 CROSS_ARTIFACT analysis integration: impact radius traverses reportable
  bridges with explainable `bridge_transitions`; low-confidence bridges appear as
  missingness/caveats; flow steps mark bridge arrivals distinctly; review and
  architecture guidance recommend `docs_for` / `implementations_of` / bridge
  follow-ups; communities weight `CROSS_ARTIFACT` at 0.6.
- Phase 3 cross-artifact Layer-2 bridges: parse maturin/PyO3 `pyproject.toml`
  and OpenAPI Generator manifests to emit `CROSS_ARTIFACT` edges
  (`builds_artifact`, `generates_code`, `binds_generated_client`) with
  confidence/evidence metadata. Edges appear in normal `edges_by_kind` stats.
- High-confidence Terraform → application-code `CROSS_ARTIFACT` bridges
  (`local-exec`, Lambda/function source paths, `handler` / `entry_point`) with
  postprocess resolution and `query_graph` pattern `bridges_from`.

### Fixes

- Manifest bridge refresh is transactional (discover-then-swap under
  `BEGIN IMMEDIATE`) so a failed rescan leaves prior bridges intact.
- Manifest File upserts no longer overwrite existing parser `file_hash` /
  `mtime_ns` metadata used by incremental skip.
- Manifest-controlled paths reject `..` / out-of-root traversal before any
  filesystem join or read.
- Markdown artifact resolution is scoped to documentation bridges so Terraform
  `handler` / `entry_point` edges are not claimed by the Markdown resolver.

### Improvements

- Restore an optional numpy BLAS matmul path for embedding hybrid search when
  the Python fallback runs (`DAGAYN_EMBEDDING_SEARCH_BACKEND=python` / `auto`).
  Vectors are cached as a process-level `(N, D)` matrix keyed on a WAL-aware DB
  stamp; ranking stays within float tolerance of the pure-Python cosine loop.
  Install with `pip install "dagayn[numpy]"` — numpy remains optional, not a
  hard dependency. `EmbeddingStore` pinning in `hybrid_search` and batched
  `embed_nodes` SELECT/INSERT are documented as shipped.

### Testing

- Add ranking-parity, matrix-cache reuse, EmbeddingStore pin-reuse, and
  numpy-vs-Python microbenchmark coverage for embedding search.
- Extend `tools/embedding_search_benchmark.py` with `--compare-numpy`.

### Performance

- Finish write-side batch upserts (#15): `upsert_edge` uses `UPDATE`/`INSERT`
  `RETURNING id` (no `SELECT id`); community member assignment uses a temp-table
  `UPDATE … FROM` join; cache `repo_root` during path normalization; avoid
  double cache invalidation inside `store_file_batch`; document §4.4 as shipped
  with statement-count regression tests.

### Documentation

- Add `docs/RECIPES.md` with copy-paste flows for watch/`session prepare`/
  `serve`, multi-repo registry → search, and optional embedding providers;
  cross-link from README and related docs.

## 4.7.0 — 2026-08-10

### Features

- Add `dagayn session prepare` to guarantee a usable+synced graph at session
  start and after mid-session checkout / worktree moves. Hooks (Claude /
  Codex / Cursor / OpenCode / Pi / Hermes) call it with a 45s self-budget;
  structure sync is Phase 1, optional local embeddings are Phase 2 when budget
  remains. Cursor re-prepares via `afterShellExecution` (and OpenCode via
  `tool.execute.after`) so HEAD-moving git commands have already landed.
- `ensure_graph_tool` / `get_minimal_context_tool` auto-refresh on empty or
  HEAD/worktree drift and inherit `dagayn serve --local-embedding` instead of
  forcing `none`. Responses expose a compact `sync` status
  (`synced` / `git_drift` / `dirty_worktree` / `empty`).

### Fixes

- Session prepare incremental updates now diff from the graph's stored
  `git_head_sha` (same order as `dagayn worktree sync`), not only `HEAD~1`.
- Hook lock contention that skips structure refresh reports `partial` when the
  graph is still unsynced, instead of `ok`.
- Cursor / OpenCode relocate hooks run after the git command, not before.

### Documentation

- Document session prepare, sync observability, and serve-mode embedding
  inheritance in COMMANDS / USAGE / LLM-OPTIMIZED-REFERENCE.

## 4.6.1 — 2026-08-05

### Fixes

- Worktree graph inheritance now replaces empty schema-only `graph.db` stubs
  (0 nodes) created by `dagayn status` / `GraphStore`, instead of treating
  file existence as a populated graph. Claude Code `SessionStart` also runs
  `dagayn worktree sync --seed-only` before `status`, matching Cursor.
- Clamp stale node line ranges in embedding materialization so
  `_comment_sentences_for_node` cannot `IndexError` when `line_start` points
  past EOF — previously `dagayn update --local-embedding` aborted mid-embed
  and never committed the update that would heal those nodes.

## 4.6.0 — 2026-08-05

### Features

- Add `ensure_graph_tool` to the default MCP surface for safe empty-graph
  bootstrap (`postprocess="minimal"`, `local_embedding="none"`). Ready graphs
  are a no-op unless `force=True`. `get_minimal_context_tool` now recommends
  it when `graph_health` is empty. Full `build_or_update_graph_tool` stays on
  the advanced/maintenance surface.

### Documentation

- Align packaged skills with the default MCP surface: everyday workflows gate
  on `ensure_graph_tool` when `graph_health` is empty; semantic-search and
  cross-repo freshness prefer ensure over advanced-only stats/build tools;
  clarify that traverse/apply/find_large helpers need `--tools all` or
  `dagayn tool`.
- Tighten skill efficiency: explore follows Decision Model instead of always
  opening architecture overview; review-delta/PR refresh only when empty/stale;
  PR deep-dives prefer snippets; reading-markdown defers impact unless needed;
  CLI fallbacks describe default vs advanced tools accurately; update
  `docs/LLM-OPTIMIZED-REFERENCE.md` usage/review sections for ensure +
  `analysis_summary`.
- Add `worktree-sync` and `implement-feature` skills; document worktree
  bootstrap in `install-dagayn`; add a docs-update-after-code-change flow to
  `review-changes` (with pointers from review-delta/PR).

## 4.5.0 — 2026-08-04

### Features

- Support Claude Code and Cursor worktree sessions end to end. New
  `dagayn worktree sync` / `dagayn worktree info` inherit the main checkout's
  `graph.db` into a linked worktree through the SQLite backup API (WAL content
  and embeddings included) and re-parse only the branch diff; inheritance also
  runs automatically at `dagayn serve` startup and before `dagayn update` /
  `dagayn status`. Disable with `DAGAYN_WORKTREE_SEED=0`.
- Add `dagayn hook-repo`, which resolves the repository an agent hook payload
  refers to from `workspace_roots`, `file_path`, or an `EnterWorktree` tool
  response, so hook scripts no longer depend on their working directory.
- `dagayn install` now maintains a managed `.worktreeinclude` block listing the
  gitignored MCP config it wrote, so Claude Code copies it into every worktree
  it creates, and registers `dagayn worktree sync` in `.cursor/worktrees.json`
  so Cursor runs it when creating a worktree for a parallel agent. Installing
  from inside a worktree also configures the main checkout.
- `dagayn worktree sync` copies the main checkout's gitignored MCP config and
  skill files into the worktree (`--no-copy-config` to opt out), which covers
  hosts that create worktrees with plain `git worktree add`.
- Claude Code hooks gained a `PostToolUse` entry matching
  `EnterWorktree|ExitWorktree` that runs `dagayn worktree sync`, and their repo
  resolution now falls back to `CLAUDE_PROJECT_DIR` when the working directory
  is outside the repository. Codex hooks omit the worktree entry.
- OpenCode's user-level plugin now resolves the repository with
  `git rev-parse --show-toplevel`, passes `--repo` on every command, and runs
  `dagayn worktree sync --seed-only` at session start so linked worktrees
  inherit the main checkout's graph.

### Fixes

- Install git hooks into the repository's shared hooks directory resolved via
  `git rev-parse --git-common-dir`, honoring `core.hooksPath`. Previously
  `dagayn install` skipped git hooks entirely inside a worktree, where `.git`
  is a file rather than a directory.
- Cursor hook scripts now resolve the repository from the hook payload and pass
  `--repo` explicitly. User-level Cursor hooks run with their working directory
  set to `~/.cursor`, so the previous cwd-dependent scripts updated the wrong
  repository (or none).
- Cursor hooks now return the JSON each event expects: `sessionStart` reports
  graph status as `additional_context`, and `beforeShellExecution` returns
  `{"permission": "allow"}` with the change analysis attached. `afterFileEdit`
  runs the update detached so the editor never blocks on it, and the hook
  timeouts were raised from 5/5/10 seconds to values a real refresh fits in.
- Cursor hook updates now reuse the local embedding arguments chosen at install
  time, matching the Claude and Codex hooks.
- `dagayn status` no longer warns about branch drift when the graph was built at
  the current commit, and points worktrees at `dagayn worktree sync` instead of
  a full rebuild.

## 4.4.1 — 2026-07-20

### Fixes

- Re-export `_git_branch_info` from the incremental facade so `dagayn status`
  no longer raises `ImportError` when printing branch metadata.
- Warn from `dagayn status` when the working copy git commit or SVN
  path/revision has drifted from the graph build metadata.
- Drop removed in-process `local:` embedding specs from the material-model
  benchmark and require OpenAI-compatible sidecar URLs instead.
- Widen Cursor `beforeShellExecution` matching so path-qualified `git`
  binaries (for example nix-profile absolute paths) still trigger the
  pre-commit graph refresh, and replace existing `crg-*` hook entries on
  reinstall so matcher updates take effect.

### Documentation

- Document Cursor install hooks and VCS drift warnings for `dagayn status`.

## 4.4.0 — 2026-07-18

### Improvements

- Update Terraform parsing to `tree-sitter-terraform` v0.2.0 and recognize 17
  additional block types.
- Expand the VS Code extension with multi-root workspace support, module
  dependency visualization, saved custom queries, node documentation panels,
  blast-radius snapshot save/compare, editor context-menu commands, and
  auto-update failure notifications.
- Align skill examples with current tool signatures and remove the obsolete
  `wiki-research` skill.

### Fixes

- Pass `--flash-attn on` to managed `llama-server` sidecars so current
  llama.cpp CLI parsers no longer treat the next flag as the Flash Attention
  mode and exit before MCP/`serve` becomes ready. Startup failures now include
  a stderr tail for diagnosis.
- Satisfy ty 0.0.61 sort-key and redundant-cast diagnostics in analysis,
  local-embedding, and state-type helpers.
- Include the VS Code test stub package in git so extension CI can run
  reliably.

### Documentation

- Update vector-search backend documentation and remove the outdated system
  BLAS requirement from the README.
- Move the architecture analysis report from the repository root into `docs/`.

## 4.3.0 — 2026-06-21

### Improvements

- Add a Rust native embedding-search backend with process-level vector caching,
  prewarm support, macOS Accelerate matrix-vector search, and SIMD dot-product
  fallbacks; remove the Python-side numpy search path while keeping a
  pure-Python fallback mode through `DAGAYN_EMBEDDING_SEARCH_BACKEND` for A/B
  testing.
- Parallelize embedding search for large matrices.
- Add typed Rust DTOs and enum-backed parser contracts for stricter
  cross-language interfaces.
- Add Pydantic boundary DTOs for state transitions, dispatchers, architecture
  analysis, refactor outputs, and answerability guidance.
- Split the embeddings, incremental build, and review tool modules into
  focused submodules.

### Fixes

- Drop the system BLAS dependency in the native embedding search backend.
- Keep the Rust embedding backend clippy-clean.
- Align typed contracts with CI checks.

### Testing

- Add an embedding search micro-benchmark.
- Expand test coverage for impact analysis scoring.
- Update markdown resolution contract assertions.

## 4.2.8 — 2026-06-15

### Improvements

- Recognize public API coverage for bare helper contracts across Rust, Python,
  JavaScript, TypeScript, Go, Java, C#, C++, PHP, Ruby, and Kotlin test styles,
  reducing false quality-check gaps when helpers are intentionally private.
- Share edge-record normalization between graph storage paths so rich edge
  metadata such as line ranges, confidence, scope, and evidence is preserved
  consistently.

### Fixes

- Keep the Rust graph backend clippy-clean by deriving the default confidence
  tier directly on the enum variant.

## 4.2.6 — 2026-06-09

### Fixes

- Keep `get_minimal_context_tool` lightweight by avoiding automatic change
  impact analysis unless callers explicitly provide `changed_files`, preventing
  CLI and MCP entry-point hangs in repositories with costly coverage inference.

## 4.2.5 — 2026-06-08

### Fixes

- Include local embedding sidecar arguments in generated AI-tool update hooks
  when installing with `--mode local-embedding` or
  `--mode local-embedding-llama`, so hook-triggered graph refreshes keep local
  vectors current.
- Preserve sidecar port, binary, and startup-timeout options consistently
  between the MCP `serve` command and generated update hooks.

## 4.2.4 — 2026-06-08

### Improvements

- Run bare BGE-M3 local embeddings through a managed `llama-server` GGUF Q8
  sidecar instead of in-process sentence-transformers, keeping Apple Metal
  execution outside the dagayn Python process.
- Document the BGE-M3 Q8 sidecar benchmark, including search-quality parity
  with sentence-transformers BGE-M3 on the smaller quality set and much lower
  observed resident memory than the PyTorch MPS path.
- Update GitHub workflow actions for the Node 24 runtime.

### Fixes

- Keep generated hook updates graph-only so MCP `serve --local-embedding`
  settings are not reused by edit-time hook refreshes.
- Default explicit in-process local sentence-transformers loading to CPU unless
  `CRG_LOCAL_EMBEDDING_DEVICE` is set.

## 4.2.3 — 2026-06-08

### Improvements

- Clarify installed skill guidance so agents consistently use semantic search
  for start-node discovery, relationship queries for specific graph evidence,
  workflow dispatchers for review/architecture/refactor decisions, and raw
  graph traversal only for bounded neighborhood follow-ups.

## 4.2.2 — 2026-05-31

### Improvements

- Include unstaged, staged, and untracked files in change review and
  incremental graph update detection.
- Add `change_file_sources` buckets so base-ref changes remain distinguishable
  from local worktree, staged, unstaged, and untracked files.
- Annotate changed nodes and relevant edges with `change_status` and summarize
  existing vs added graph entities in `change_entity_summary`.

## 4.2.1 — 2026-05-27

### Fixes

- Update the `wiki-research` skill for the simplified static `dagayn visualize`
  export surface and explicitly avoid the removed interactive HTML/webserver
  workflow.

## 4.2.0 — 2026-05-27

### Changes

- Remove the interactive HTML graph visualization from `dagayn visualize`.
  Static exports now require an explicit `--format` value: `graphml`,
  `mermaid-c4`, `svg`, `cypher`, or `obsidian`.
- Remove `dagayn visualize --serve` and the local webserver path.

### Improvements

- Reduce architecture-analysis noise by separating code/docs/test scopes,
  classifying low-signal knowledge-gap findings, and adding edge-shape metrics
  for single-file communities.
- Add compact `_runtime` metadata to tool responses so agents can distinguish
  long-lived MCP processes from direct CLI runs.
- Add Rust parser type-reference edges for local type identifiers to reduce
  false isolated-node leads.

### Fixes

- Keep the Rust parser clippy-clean after the new type-reference traversal.

## 4.1.4 — 2026-05-25

### Fixes

- Calibrate `refactor_tool(mode="dead_code")` confidence so public APIs,
  ambiguous symbol names, and candidates without readable source are reported
  as lower-confidence review leads instead of ordinary deletion candidates.

## 4.1.3 — 2026-05-25

### Fixes

- Classify Rust `#[test]` functions as `Test` nodes even when their names do
  not start with `test`, reducing false-positive graph quality test gaps.

## 4.1.2 — 2026-05-25

### Fixes

- Apply repository-wide ruff formatting so main CI passes after the 4.1.x
  remediation releases.

## 4.1.1 — 2026-05-25

### Fixes

- Restore strict CI compatibility for ruff, ty, and Rust clippy after the
  interface remediation release.

## 4.1.0 — 2026-05-25

### Improvements

- Align the MCP and CLI fallback tool surface around public `*_tool` names,
  bounded `top_n` output, and shared `detail_level` arguments.
- Make fallback responses easier to act on by adding result counts, confidence,
  zero-result reasons, and next-action hints where they were missing.
- Keep installed Codex skills and MCP interface guidance in sync with the
  remediated tool contracts.

### Fixes

- Preserve calibrated documentation evidence types in minimal outputs.
- Normalize zero-result and dispatcher error contracts across graph query,
  flow, review, architecture, semantic search, and refactor tools.
- Keep `dagayn.__version__` aligned with the released package version.

## 4.0.6 — 2026-05-24

### Improvements

- Ship numpy as a standard dependency so embedding search uses the vectorized
  cosine-similarity path in default installs.
- Prefer persisted hub and bridge centrality scores even when callers pass a
  graph snapshot, avoiding runtime betweenness centrality during suggested
  question generation.
- Sample large-graph Rust centrality sources by stable hash instead of sorted
  prefix so approximate bridge scoring does not miss connected regions.
- Generate suggested architecture questions as a native Rust analysis unit when
  using the Rust graph store, avoiding Python snapshot materialization.

### Fixes

- Keep `dagayn serve` importable on Python 3.14.0b4 by applying compatibility
  shims before importing FastMCP dependencies that still reference older
  CPython typing and `collections.abc` surfaces.

## 4.0.5 — 2026-05-24

### Fixes

- Revert the managed local embedding runtime to a single `llama-server`
  implementation and remove the slow `mlx-openai-server` path.
- Update local embedding documentation and tests so the `low` preset consistently
  uses the llama.cpp GGUF model on every platform.

## 3.2.0 — 2026-05-17

### Features

- Add `dagayn build --force` to force a full graph rebuild even when an existing
  graph database is present.
- Teach installed skills how to follow explicit Markdown ↔ code documentation
  traceability through `dagayn:` directives, `docs_for`, and
  `implementations_of`.

### Improvements

- Clarify Markdown `CROSS_ARTIFACT` resolution semantics for unresolved or
  ambiguous code-span references.
- Extend review, exploration, debug, refactor, and architecture skills so
  documentation bridge edges are considered when they affect the task.

### Fixes

- Pass install-time skill rendering context explicitly so `ty` can type-check
  the `dagayn install` command path.

## 3.1.0 — 2026-05-17

### Features

- Add install-time skill rendering so search and graph-build skills adapt to
  the selected embedding mode (`fts`, `local`, or `remote`).
- Add operational skills for dagayn installation, semantic search, wiki
  research, and cross-repository workflows.
- Make `build_or_update_graph_tool()` inherit the local embedding preset from
  `dagayn serve --local-embedding low|high`; explicit
  `local_embedding="none"` remains available for deliberate FTS-only refreshes.
- Prefer the globally installed `dagayn serve` command in generated MCP config
  when `dagayn` is available on `PATH`, matching `uv tool install` workflows.

### Improvements

- Align packaged skills with the 3.x MCP dispatcher surface and remove stale
  split-tool names.
- Refresh graph exploration, debugging, review, refactor, and Markdown authoring
  skills with token-efficient graph-first workflows.
- Make Markdown symbol checks robust under hybrid semantic search by requiring
  exact symbol matches for `CROSS_ARTIFACT` resolution.

### Fixes

- Avoid duplicate AGENTS/CLAUDE instruction injection when an existing dagayn
  heading is present without a marker.
- Ensure `dagayn install` rewrites managed skill content while preserving
  unrelated user-created skills.

## 2.3.5 — 2026-04-30

### Performance

- `get_impact_radius_sql`: replace `get_edges_among` with temp table JOIN (B5)
- `find_dependents`: batch frontier lookups, reducing N+1 to 3 queries/hop
- `store_file_batch`: batch processing in `full_build` and `incremental_update` (A2)
- Add mtime-based incremental skip (migration v11, `mtime_ns` column)
- `find_dead_code`: batch-preload edges, reducing O(N) SQL to O(1) lookups
- Batch postprocessing `CROSS_ARTIFACT` ref resolution (N+1 → 3 queries)
- `get_local_subgraph`: batch DFS traversal via recursive CTE
- Vectorize embedding search with numpy BLAS and process-level matrix cache
- Batch flow INSERT/DELETE with `executemany` and `IN (?,…)`
- Batch community INSERT/UPDATE in `_clear_and_store_communities`
- migration v10: add `idx_nodes_parent_name(parent_name, name)` index
- Cache `parse_diff_ranges` and `embed_query` results with `lru_cache`
- Pin `EmbeddingStore` per-process; batch `embed_nodes` hash lookups
- Bulk-insert nodes/edges with `executemany`, use `RETURNING id` in upsert
- SQLite PRAGMA tuning, parser worker singleton, token-estimate fix

## 2.3.4 — 2026-04-30

### Features

- Add `writing/reading-markdown-document` skills with global install support (#1)

### Performance

- Pin sqlite connection, batch node lookups, add profiler scaffold (#2)

### Refactoring

- Split megafiles into focused packages (Phase 1–2)
- Split `parser/core.py` (3476 → 1269 lines) into focused modules
- Split `extension.ts::registerCommands` into feature modules (Phase 3-1)
- Extract `graphWebview` HTML/CSS to static assets (Phase 3-2)
- Add Protocol classes to lift SAP abstractness (Phase 4)

### Fixes

- Resolve lint and type-check errors
- Update notebook parity snapshot
- Apply ruff-format to `parser/_protocol.py`

## 2.3.3 — 2026-04-27

### Features

- Expand bridge detection to 13 languages (file_io, subprocess, FFI)
- Add cohesion filter and file-I/O bridge detection
- Add unified multi-language CROSS_LANGUAGE edge extractor
- Add Markdown → code `CROSS_ARTIFACT` edges (doc-to-symbol bridge)
- Add SAP metrics and unify SDP/SAP edge set
- Add ADP/SDP analysis tools; fix Python relative import resolution
- Add Mermaid C4 export
- Add markdown documentation policy to `dagayn install`
- Add markdown parser support

### Refactoring

- Extract tree-sitter language extractors and walkers (A.3+A.4)
- Extract bespoke-parser languages into `dagayn/parser/` (A.2)
- Split parser shared infra into dispatch/grammars/bridges modules
- Split `cli.py` into `cli/` package with command modules
- Split `graph.py` into `graph/` package (types/helpers/core)
- Convert `dagayn/parser.py` monolith to `parser/` package
- Rename `CROSS_LANGUAGE` → `CROSS_ARTIFACT` edge kind
- Migrate vendored grammar sources to dynamic loading system
- Rename VS Code extension and rebrand to `dagayn`

### Fixes

- Exclude dev-environment artifacts from vendor grammar sources
- Filter short plain-word identifiers from markdown code-span candidates
- Resolve grammar archive structure and binding injection
- Enforce HTTPS-only URL before `urlopen` in `vendor_grammars`
- Skip grammar vendor during editable install
- Remove dead code modules; fix test expectation
- Resolve architecture lint and typing

### Tests

- Add cross-package Java integration tests for SAP/SDP
- Add comprehensive test coverage for analysis and exports
- Add multi-file language tests

## 0.1.0 — Initial dagayn fork

- Forked from `code-review-graph` by Tirth Kanani and established `dagayn` as an independent project
- First-class Terraform parsing support
- Markdown structure parsing with directive-based dependency extraction
- Graph registration paths unified to repository-root-relative
- Package name, CLI, and storage directory unified under `dagayn`
- See [NOTICE](NOTICE) for upstream attribution

## 2.9.0 — 2026-05-13

### Features

- Embedding progress bar: `dagayn update --local-embedding` now shows a live
  progress bar (nodes/s, ETA) on stderr when running interactively
- `CRG_OPENAI_TIMEOUT` env var: controls the per-call HTTP timeout for the
  OpenAI-compatible embedding provider (default 120 s); local embedding runs
  automatically inherit `--local-embedding-timeout` so large/slow models no
  longer hit the 120 s ceiling
- `dagayn serve --local-embedding {low,high}`: managed llama-server sidecar
  for semantic search during MCP sessions
- `dagayn install --local-embedding {low,high}`: bakes the llama-server flags
  into the generated MCP server entry so the model is available after restart
- FTS search-quality benchmark (`dagayn/eval/`) with 12 labelled queries;
  results published in `docs/LOCAL-EMBEDDINGS.md` and `README.md`

### Fixes

- Local embedding runs now set `CRG_OPENAI_TIMEOUT` to the startup-timeout
  value, preventing spurious HTTP timeouts on slow/large GGUF models

## 2.9.1 — 2026-05-14

### Improvements

- MCP semantic search now inherits the embedding mode selected for `dagayn serve`:
  `--local-embedding {low,high}` defaults search to the managed local
  OpenAI-compatible sidecar, and `--remote-embedding {openai,google,minimax}`
  defaults search to the selected remote provider.
- `hybrid_search` test deboost: nodes detected as test code (`is_test=True`)
  are multiplied by 0.6× during boosting so source ranks above the tests
  that exercise it. Tests remain visible (deboost, not filter). Each
  result dict now exposes `is_test: bool`.
- RRF default `k` changed from 60 to 10 so the `score` field spreads over
  ~0.05–0.2 instead of being compressed into 0.015–0.016 with L2-normalised
  embeddings. Item order is preserved.
- Natural-language identifier extraction: `hybrid_search` now extracts
  snake_case / camelCase / PascalCase tokens from the query and fires an
  extra FTS arm per identifier, so phrases like
  "tests for embed_graph" still match the `embed_graph` symbol directly.

## 2.10.0 — 2026-05-14

### Features

- `dagayn install --mode {fts,local,remote}` makes the three install
  patterns first-class CLI choices.  Each mode has paired sub-options:
  `--preset {low,high}` for local, `--provider {openai,google,minimax}`
  for remote.  When `--mode` is omitted on a TTY, the user is prompted
  interactively; under `-y` or a non-TTY stdin the install fails fast
  with a helpful error.  Legacy `--local-embedding low|high` continues
  to work as a shortcut for `--mode local --preset $X`.
- `--mode remote` prints the provider-specific environment variables the
  user needs to set in the shell that launches their AI coding tool
  (e.g. `CRG_OPENAI_API_KEY`, `CRG_OPENAI_BASE_URL`, `CRG_OPENAI_MODEL`
  for `openai`).  The MCP server inherits those at launch time.

## 2.10.1 — 2026-05-15

### Fixes

- Re-running `dagayn install` with local or remote embedding enabled now updates
  existing MCP config entries and dagayn-generated hooks instead of leaving the
  old `dagayn serve` / `dagayn update` arguments in place.
- Re-running `dagayn install` now refreshes dagayn-managed skill Markdown
  placements from the packaged source, replacing stale skill content while
  preserving unrelated user-created skills.
- Align `TESTED_BY` scoring semantics across Python and Rust analysis paths:
  production symbols now consistently point to the test symbols that cover
  them, matching parser output and schema documentation.
- Make sampled bridge-centrality scoring deterministic.
- Avoid reporting SAP violations for scopes with no eligible concrete or
  abstract types.

## 2.11.0 — 2026-05-16

### Features

- Add explicit documentation bridge directives for Markdown, Python comments,
  and Terraform comments. Directives emit `CROSS_ARTIFACT` edges for
  `implemented_by`, `implements_contract`, `explained_by`, `has_runbook`,
  `problem_described_by`, `discussed_by`, `discusses_artifact`, and
  `raises_issue_for` relationships.
- Add `query_graph` patterns `docs_for` and `implementations_of` so agents can
  traverse documentation relationships in either direction without storing
  duplicate inverse edges.

### Documentation

- Document the documentation bridge role model and authoring-site policy in the
  cross-artifact edge specification.
