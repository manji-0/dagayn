# dagayn integration notes for Gemini-family tooling

`dagayn` is the documented product name for this fork. Upstream `code-review-graph` compatibility remains in code, but docs and examples in this repo should speak in terms of `dagayn`.

Recommended workflow:

1. run `dagayn install` in the repository you want to wire up
2. build the graph with `dagayn build`
3. use MCP tools such as `get_minimal_context_tool`, `review_tool`,
   `query_graph_tool`, and `flow_tool`
4. refresh with `dagayn update` or `dagayn watch`

The fork is especially useful in repositories that mix application code, docs, and Terraform.

MCP responses are evidence-ranked leads, not verdicts. Prefer `next`,
`missingness`, and `zero_result_reason` before
falling back to legacy raw fields. Documentation bridge results distinguish
`authored`, `extracted`, and `heuristic_reachable` evidence.

<!-- dagayn MCP tools -->
## MCP Tools: dagayn

**This project has a dagayn knowledge graph. Use the dagayn MCP tools before
grep, glob, or whole-file reads to explore the codebase.** The graph is
cheaper and gives structural context (callers, dependents, tests, linked
docs) that file scanning cannot. Fall back to file search only when a graph
result is missing, stale, ambiguous, or truncated, or `source_of` cannot
supply the span.

### Workflow

<!-- dagayn workflow -->
Orient → locate → read → trace → judge → confirm. Enter at the phase the task
needs, and close the loop after an edit with `review_tool`.

1. **Orient**: `get_minimal_context_tool(task=...)` reports `sync.state` and
   the first calls for the task.
2. **Locate**: `semantic_search_nodes_tool` turns a description into a
   `qualified_name`.
3. **Read**: `query_graph_tool(pattern="source_of")` returns the live span.
4. **Trace**: `query_graph_tool` (`callers_of`, `callees_of`, `tests_for`,
   `docs_for`) and `flow_tool(mode="entry_points")`.
5. **Judge**: `review_tool`, `architecture_analysis_tool`, or
   `refactor_tool` answer with `findings`; an empty list means nothing to act
   on.
6. **Confirm**: `source_of` on each finding's place, a test, or a
   reproduction.

Every reply ends with `next`: at most three calls with complete arguments and
a `why`. Follow it unless the task points elsewhere; `[]` means the answer is
complete. `status="ambiguous"` answers each of up to five nodes that carry
the name in `answers` (but for `source_of`), with the full query of any cut
answer in `next`; otherwise `next` holds one retry per candidate.
`missingness` lists only the gaps that limit that reply. Full contract:
`get_docs_section_tool(section_name="workflow")`.
<!-- /dagayn workflow -->

Per task: a review starts at `review_tool(mode="changes")` (read `findings`
before any drill-down); a bug or a feature at `semantic_search_nodes_tool`;
structure at `architecture_analysis_tool` (`units`, `unit_edges`,
`findings`); a rename at `refactor_tool(mode="rename")`, applied with
`apply_refactor_tool` in the same `dagayn serve` session. Pass `depth` to
callers_of/importers_of for a transitive chain.

<!-- dagayn markdown policy -->
## Markdown documentation policy: declare dependencies via directive comments

In Markdown that dagayn indexes, declare a real dependency on another section
or document with an HTML comment on its own line in the dependent section
(directly under its heading is clearest; anywhere in the section outside code
counts), so the graph records it (`DEPENDS_ON` / `IMPORTS_FROM`) and impact
analysis sees it:

```markdown
<!-- <kind> <target> -->
```

- `<kind>`: `constrained-by` (bounded by the target), `blocked-by` (cannot
  proceed until it resolves), `supersedes` (replaces it; place it in the new
  document), or `derived-from` (built from it).
- `<target>`: `#section-slug` (same document), `./path.md`, or
  `./path.md#slug`. Slugs are lowercase with punctuation removed and each
  space or hyphen turned into `-`, not collapsed (`## Stage 1 — Outline` →
  `stage-1--outline`). External URLs stay ordinary links.
- No real dependency, no directive. The `writing-markdown-document` skill
  has the full rules.
