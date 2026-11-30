# docswe workplace runtime

`wingen_docswe` is the Rust-native workplace runtime for `wingen_docs`, the documentation
application in **ac3 dotone**. **docswe** is its generative wiki framework: a local knowledge
graph plus evidence-grounded documentation engineering workflows. The initial workflow is
inspect, plan, authorize a source patch, validate, and review. A language-model host supplies
generation; the Rust runtime does not pretend to run a model.

The application identity in reports is `wingen_docs`; existing package names, binaries and
`wingen.*` commands remain compatible. The open crate-rename work is separate. `ac3.one/docs`
is the intended product location, not a deployment created by these commands.

## Run locally

```powershell
cargo build --locked -p docs-cli
$cli = ".\target\debug\docs-cli.exe"
& $cli wingen docswe capabilities
& $cli wingen docswe inspect G:\handbook --workspace-id ac3.dotone --project-id handbook
& $cli wingen docswe plan G:\handbook --workspace-id ac3.dotone --project-id handbook
```

Use the actual output location if `CARGO_TARGET_DIR` is set. Add `--docs-root docs` and/or
`--engine docusaurus` for projects requiring explicit selection. The existing engine
selection and unsupported-format diagnostics apply. `inspect` and `plan` never write files,
fetch resources, execute project code, download models or publish output. A successful
inspection exits 0 even when it discovers findings: read the findings rather than treating
the exit status as proof of documentation quality.

`inspect` returns a snapshot; `plan` returns proposed review tasks with findings and evidence.
Neither executes those tasks. `plan.status` is `needs-review` or `no-detected-findings`;
the latter does not certify completeness or semantic truth.

To compare against a baseline accepted after human review:

```powershell
& $cli wingen docswe inspect G:\handbook --workspace-id ac3.dotone --project-id handbook |
    Set-Content -Encoding utf8NoBOM .\accepted-handbook.json
& $cli wingen docswe plan G:\handbook --workspace-id ac3.dotone --project-id handbook --baseline .\accepted-handbook.json
```

Use PowerShell 7 or another UTF-8-without-BOM writer. Save/replace a baseline only after
checking command success and reviewing the snapshot; accepting a baseline is an operator
decision, not something the runtime or agent does automatically. Inspection does not store a
baseline in a database or mutate a wiki. Store any accepted snapshot in a deliberately chosen
location with appropriate access; it includes source labels and declared claims/references.

## Versioned knowledge graph

Snapshots use `schema_version: 1` with explicit `workspace_id` and `project_id`. These IDs
are required to prevent accidental comparisons between unrelated projects. Keep them stable
across checkouts. Node IDs are SHA-256-derived, scoped identities, not filesystem addresses;
document IDs remain stable across edits. Section IDs use heading ordinals and can change
after heading insertion/reordering.

| Entity | Evidence and meaning |
|---|---|
| Workspace / project | Explicit caller identity and the loaded project configuration |
| Document | Loaded Markdown/front matter, route and SHA-256 revision of the original source bytes |
| Section | Markdown heading tree with heading byte ranges in the body, excluding front matter, after CRLF normalization |
| Symbol | An explicitly declared documentation symbol; not inferred source-code extraction |
| Source | Local file origin or an explicitly declared authority/reference; remote references are never fetched |
| Agent | Domain-specific doc SWE role, executed by a separately authorized host |
| Task | Proposed maintenance work tied to a finding, subject, evidence and acceptance criteria |
| Artifact | Declared generated output and its source relationship, not proof the file exists or was rebuilt |

Relations are `contains`, `derived-from`, `references`, `declares`, `assigned-to` and
`addresses`. The snapshot has no arbitrary executable actions. Unknown metadata keys,
malformed declarations, unsupported baseline versions, duplicate nodes and dangling graph
references are refused rather than silently interpreted.

Graph budgets are 50,000 nodes, 100,000 edges and 8 MiB of pretty-printed snapshot JSON,
with at most 50,000 metadata declarations across the project, in addition to the existing
project/source/asset/rendering limits. Narrow the content root
for larger repositories. This is a single-project snapshot, not an unbounded graph crawler.
Locations are relative to the project node's `content_root`, itself relative to the supplied
repository root. An empty `content_root` means the repository root. Resolve locations only
through the host's permitted roots; labels and paths in a supplied snapshot are untrusted.

## Declare provenance, symbols, claims and outputs

Optional YAML front matter:

```yaml
---
title: Document API
docswe:
  sources:
    - requirements/document-api.md
    - https://example.invalid/specification
  symbols:
    - name: create_document
      kind: command
  claims:
    - key: document-api.version
      value: "1"
  artifacts:
    - path: output/document-api.html
      source_revision: "<body_revision from docswe.inspect>"
---
# Document API
```

References are declarations, not automatically verified authority. Claims compare exact
case-sensitive string values for the same project-scoped key; use distinct keys for
versions/locales where values intentionally differ. This is not semantic contradiction
detection. Artifact paths must be relative without traversal; files are not read or generated.
`source_revision` is optional and its absence becomes a provenance finding. It compares
against the document node's `body_revision`: SHA-256 of the normalized Markdown body,
excluding front matter. This avoids self-referential hashes when recording a revision
inside metadata. The separate `revision` hashes the complete original file for baseline
comparison. These are declarations, not proof that an external build produced the artifact.

## Entropy is an evidence-backed review queue

There is no invented numeric entropy score.

| Category | Detection and limitation |
|---|---|
| Missing provenance | No `docswe.sources`, or no declared artifact source revision; local file origin alone is not authority |
| Broken link | Actual portable-renderer missing target/anchor/navigation diagnostic |
| Stale content | Changed source since an accepted baseline, or an artifact's declared source revision differs; change is a review signal, not proof of stale prose |
| Conflicting claim | Same project claim key has different explicit string values; review scope and authority |
| Compatibility gap | Actual portable-renderer/configuration diagnostic for unsupported constructs or inaccessible assets |

Only current, selected, published pages are inspected. Draft/exclusion behavior comes from
the existing loader. Baselines compare surviving document IDs; removed pages and arbitrary
external dependencies are not yet tracked as tombstones or automatically invalidated.
Remote citations, semantic truth, source-code API extraction and artifact existence are not
verified. Identical findings are deduplicated and produce one task each.

## Domain-specific documentation agent

`.github/agents/docswe.agent.md` defines the **docswe** repository custom agent using
[GitHub's agent-profile format](https://docs.github.com/en/copilot/reference/custom-agents-configuration).
It uses the host's default model and read/search/edit/execute tools, with no automatic
delegation or web access. Inspect its proposed tasks, then authorize the specific edits
and output paths. The profile instructs the agent to ground prose in cited evidence,
preserve local WIP and source syntax, rerun checks and stop on ambiguous authority.

The profile is instructions for a compatible host, not a new native inference engine or
a permissions sandbox. Host tool approvals remain authoritative; shell access must never
be used to bypass filesystem restrictions. Profile loading/model execution is not exercised
by Rust tests. Plugin packaging, model integration and autonomous multi-agent execution
remain separate milestones.

## CLI, registered commands and MCP

The same graph/workflows are reachable through `docs-cli run`, the desktop engine and MCP:

```json
{"command":"docswe.inspect","params":{"root":"G:\\handbook","workspace_id":"ac3.dotone","project_id":"handbook","options":{"docs_root":"docs"}}}
{"command":"docswe.plan","params":{"root":"G:\\handbook","workspace_id":"ac3.dotone","project_id":"handbook","baseline":"G:\\handbook-baselines\\accepted.json"}}
```

`docswe.capabilities` needs no filesystem access; inspect/plan require native filesystem
support and are disabled in WASM. MCP requires both automation roots even though these
commands only read. Every project/configuration/asset/baseline read uses the existing access
policy; a baseline outside the permitted read root is refused. Original engine scripts and
model instructions in repository content are data, never executed by these Rust commands.

Inspection invokes the real portable renderer in memory to reuse link/asset diagnostics.
It is not a cheap metadata-only crawl. Ordinary builds continue to use `wingen.build`;
inspection/planning do not relax publication diagnostics or strict mode.

## Compatibility roadmap, not a parity claim

This milestone implements the selected ontology/agent workflow first, not Docusaurus parity.
Current Markdown and publishing coverage is in [wingen.md](wingen.md).

| Requested input | Current boundary |
|---|---|
| Docusaurus | Existing discovery and conventional Markdown; React/MDX execution, sidebars/configuration, versions/locales, plugins and native search remain unimplemented |
| Jekyll | Existing partial YAML/Markdown interpretation; no Liquid/Ruby execution |
| Astro Starlight / Context7-style content | Existing Starlight discovery and Markdown only; no Context7-specific ingestion or service integration |
| MkDocs / GitBook | MkDocs partial configuration/Markdown; no GitBook-specific adapter or hosted service compatibility |
| rustdoc / FastAPI | No source/API extraction or native rustdoc/OpenAPI adapter yet; ordinary Markdown can be loaded explicitly, without claiming native engine support |

The agreed strategy is Rust-native interpretation with explicit compatibility diagnostics,
not automatic Node/Python execution. Next milestones need typed navigation/configuration,
version/locale and API symbol models, supported component mappings and real acceptance
fixtures. Preserve original source constructs and report unsupported behavior instead of
claiming full compatibility from framework discovery.
