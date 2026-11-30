# Document and agent integration roadmap

This is a task-oriented delivery plan, not a claim of completed engine support.
Ship the current application rename before starting behavioral changes. Preserve local WIP
and original license/provenance information; commit and push small validated milestones.

## Current delivery focus: docswe workplace

The [docswe workplace runtime](docswe.md) implements the selected first milestone:
a versioned local knowledge graph, explicit provenance/claim declarations, renderer-backed
entropy findings, accepted-baseline review signals and proposal-only doc SWE workflows.
The application is `wingen_docs`; the runtime is `wingen_docswe`, in ac3 dotone.

Next, develop Rust-native compatibility with typed configuration/navigation, versions/locales,
API symbol ingestion and supported component mappings. Discovery and Markdown conversion
are not Docusaurus parity. Do not automatically execute Node/Python toolchains, repository
extensions, models or task proposals. The broader HTML/plugin/adapter work below remains
planned unless its own acceptance gates have been completed.

## 1. Freeze document contracts

- [ ] Inventory existing HTML import/export coverage and silent conversion failures.
- [ ] Define separate word-processing, source-preserving HTML, docs-project and chunk kinds.
- [ ] Define capability results with supported/partial/unsupported status, source locations,
  diagnostics, asset references, version metadata and resource budgets.
- [ ] Extend the shared command registry first so desktop, CLI, MCP and plugin behavior agrees.
- [ ] Establish representative acceptance fixtures and supported-version ranges.

## 2. Create and edit HTML documents

- [ ] Preserve original DOM/source, CSS, metadata, unknown constructs and resource references.
- [ ] Implement blank documents/templates, open, save, save-as and encoding handling.
- [ ] Replace empty-result fallbacks with explicit conversion and fidelity diagnostics.
- [ ] Add source editing and transactional structured edits with stable node/source IDs.
- [ ] Synchronize supported visual edits with source, selection, undo/redo and dirty state.
- [ ] Preserve unsupported HTML/CSS/JavaScript on save; reject ambiguous edits.
- [ ] Handle local assets, semantic structure, accessibility, tables, lists, links and images.
- [ ] Extend existing checks for malformed input, encodings, round trips and edit fidelity.

## 3. Render and preview HTML

- [ ] Define supported CSS cascade, inheritance and layout behavior using shared Rust codecs.
- [ ] Add native preview, standalone export and distinct print/screen rendering targets.
- [ ] Add visible-browser preview and reload/source mapping; do not silently execute scripts.
- [ ] Add image/PDF export and explicit unsupported-feature diagnostics.
- [ ] Confine resources to authorized roots; reject traversal and unsafe URL schemes.
- [ ] Require explicit opt-in for network access, scripts and executable project extensions.
- [ ] Qualify native and WASM output independently with pinned fonts and real renderers.

## 4. Implement docs/wiki adapters

- [ ] Build detection, version/configuration inspection, creation, validation, build, serve,
  cancellation, output discovery and shutdown into a common adapter contract.
- [ ] Invoke real native tools with bounded arguments, processes, working roots and logs.
- [ ] Preserve native front matter, templates, directives, components and navigation source.
- [ ] Map generated routes, assets, references, search, versions, localization and diagnostics.
- [ ] Discover actual tool commands/schemas; require permission for installs and publishing.
- [ ] Maintain a verified per-engine feature matrix; generic HTML conversion is not full support.

For each engine, complete creation, source/configuration editing, native build/preview,
diagnostic mapping and representative interoperability checks:

| Engine | Native features to qualify |
|---|---|
| Mintlify | Docs configuration, MDX/components, navigation, OpenAPI; distinguish local and hosted features |
| Docusaurus | MDX/React, sidebars, docs/blog, versions, localization, themes, plugins and search |
| Astro Starlight | Astro collections, Markdown/MDX, components, front matter, sidebar, localization and search |
| MkDocs | YAML navigation, Markdown extensions, themes/plugins, Material and generated search |
| Sphinx | reStructuredText/MyST, toctrees, directives/roles, domains, cross-references and autodoc |
| Hexo | Site configuration, posts/pages, front matter, themes, generators, plugins and taxonomy |
| DocFX | Managed-reference metadata, YAML/Markdown, TOC, xrefs, templates and search |
| Doxygen | Doxyfile, extraction filters, symbol graphs, HTML/XML output and assets |
| rustdoc | Cargo/rustdoc, modules/items, intra-doc links, examples/doctests and search assets |
| Adaptive Cards | Schema versions, host configuration, inputs/actions, data binding and actual host rendering |
| Jekyll | YAML/front matter, Liquid, layouts/includes, collections, permalinks and Pages constraints |

- [ ] Add VitePress, VuePress, Hugo and Antora through the same acceptance gates.
- [ ] Evaluate GitBook, Wiki.js and Obsidian-style integration separately where hosting,
  authentication, synchronization or backlinks change the contract.

## 5. Connect doc_chunks, AMP and EmBuddy

- [ ] Reconcile `G:\doc_chunks` representations: typed MCP tiles use `document_id` /
  `chunk_index`; the JS library/schema use `documentId` / `sequence` and positions.
  Do not silently treat these as one schema or assume the MCP entry point is a library API.
- [ ] Define versioned chunk export/import preserving document IDs, chunk IDs, order,
  sections, source positions, references, content hashes and editing provenance.
- [ ] Expose local extraction and bounded chunk MCP workflows without automatic cloud upload.
- [ ] Add verified docs CLI/MCP descriptors and examples to
  `G:\adaptive-manifest-protocol`, its types, registries and documentation.
  An MCP server is not an ACP agent.
- [ ] Use existing AMP negotiation/schema/capability mechanisms rather than fabricated tools.
- [ ] Add a local `G:\embuddy` adapter preserving source IDs and metadata alongside vectors.
- [ ] Resolve search hits to source chunks; invalidate stale embeddings after edits and
  preserve existing store/cache migration behavior.
- [ ] Select local models explicitly; make network downloads opt-in.
- [ ] Preserve AMP's unrelated `scripts\toolbox.ps1` and EmBuddy's existing README edits.
- [ ] Run existing Node/TypeScript checks and supported Python 3.14 checks; commit/push each
  repository independently. System Python 3.15 is outside EmBuddy's declared range.

## 6. Deliver agent plugin 1.0

- [ ] Confirm plugin hosts and validate their real manifests/schemas before creating metadata.
  Provisional scope is a Copilot CLI plugin plus client-neutral MCP distribution.
- [ ] Package versioned metadata, skills, agents and bounded MCP permissions.
- [ ] Implement create/open/edit/inspect/validate/render/export, HTML source/visual edits,
  docs-project build/preview and chunk retrieval against the real commands.
- [ ] Define authoring/review/rendering roles, explicit stop conditions and bounded handoffs.
- [ ] Distinguish read-only/mutating actions and preserve unknown-outcome/no-replay semantics.
- [ ] Document binary discovery, installation, upgrades, uninstall, offline use and failures.
- [ ] Verify actual plugin discovery/installation and end-to-end MCP client behavior.
- [ ] Qualify fidelity, denied roots/network, missing tools and unsupported syntax.
- [ ] Label the release 1.0 only after every declared capability passes its acceptance gate.

## 7. Qualify website and release

- [ ] Build for `https://darbotlm.github.io/docs/` with correct base path, routes and assets.
- [ ] Keep application navigation on the docs repository and Pages origin only.
- [ ] Select a publishing method separately; inherited workflows stay intentionally removed.
- [ ] Qualify native/WASM packaging, independent installer identities and plugin distribution.
- [ ] Keep source commits separate from signing, package publication and hosted deployment.

After each command, inspect its outcome and distinguish verified behavior, baseline failures
and change-caused regressions. Never substitute fake tools, embeddings or rendering results.
Dependency migrations remain separate from the rename and these feature iterations.
