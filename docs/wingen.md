# wingen_docs

`wingen_docs` publishes existing repository Markdown and assets through a native Rust
project engine. It produces a portable HTML wiki, a static
HTML website, a scrolling HTML presentation, or a DOCX/ODT document. **This is not yet full compatibility with
the documentation frameworks listed below.** Detection and native rendering are separate
capabilities; `wingen capabilities` exposes that distinction to programs as well as people.

## Run

```powershell
cargo build --locked -p docs-cli
docs-cli wingen capabilities
docs-cli wingen discover G:\repository
docs-cli wingen build G:\repository G:\output\wiki.html --docs-root docs --strict
docs-cli wingen build G:\repository G:\output\website --docs-root docs --format site
docs-cli wingen build G:\repository G:\output\deck.html --docs-root docs --format deck
docs-cli wingen build G:\repository G:\output\handbook.docx --docs-root docs --format docx --strict
docs-cli wingen build G:\repository G:\output\handbook.odt --docs-root docs --format odt --strict
```

The output parent directory must exist; the destination must **not** exist. Builds never
overwrite files. A website creates a new directory; other formats each create one file.
Use `--title "Handbook"` to override the title. `--docs-root` is relative to the repository,
and narrows discovery and content selection; it does not change the permitted asset boundary.
Select `--engine mkdocs`, for example, when several configurations share a directory.
Engine identifiers are listed by `capabilities` (`starlight`, `docfx`, `opendocument`, etc.).

The JSON build report includes `status`, `engine`, `output`, page and asset counts, output
files, destination and diagnostics with source paths. Exit **0** means the portable build
has no detected compatibility diagnostics; it does not certify original-framework parity.
Exit **2** means partial output was written. Exit **1** means invalid input, an I/O error,
or strict refusal. `--strict` refuses a build with diagnostics **before writing output**.
An I/O failure during writing may leave partial output; the error identifies its location.

Open `wiki.html` directly in a browser. Navigation and cross-page anchors work without a
server, JavaScript or network resources. Browser Find searches the complete wiki. Website
pages have stable filenames derived from source paths; the sidebar and rewritten links
connect them. These filenames are portable output addresses, not the original framework's
route layout. A deck presents one source page per scrolling slide, with print page breaks;
it does not yet provide speaker notes, slide splitting, keyboard presentation controls,
animations, PPTX or ODP output.

## Native content contract

- CommonMark with tables, task lists, strikethrough, footnotes and heading IDs.
- YAML front matter, title inference, `draft`/`published`, slug/permalink aliases and
  duplicate-route rejection. Source Markdown and metadata remain in a separate project
  model instead of being reduced to word-processing paragraphs.
- Relative Markdown links, directory index links, root-relative aliases, headings and
  repeated headings. Missing targets/anchors produce diagnostics. Query strings on local
  documentation links are not preserved.
- Embedded PNG, JPEG, GIF, WebP, AVIF and SVG images, and linked local PDF assets.
  Common `public`/`static` roots are considered. Remote image URLs are omitted with a
  diagnostic. Remote hyperlinks remain links; the generator never fetches them.
- Sanitized raw HTML. Scripts, event handlers, arbitrary styles and forms are not supported;
  pages containing raw HTML carry a conservative diagnostic, so strict builds refuse them.
  Sanitization is intentional, not source-preserving HTML editing. Component-bearing MDX
  is partial: source tags are escaped where detected and expressions are not evaluated.
- Light/dark colors, responsive navigation, visible focus, a skip link, semantic headings,
  and print styles. No embedded font files or handwritten JavaScript.

There is no syntax highlighting, mathematical typesetting, diagram execution, repository
code extraction, incremental/watch build, localization, authentication or generated search
index yet. Excluded/draft pages are not emitted. Navigation is flattened; group structures
and external navigation items are not reproduced.

## Framework coverage

| Input | Detected configuration | Native interpretation now | Remaining native adapter work |
|---|---|---|---|
| Markdown | no framework required | Markdown, front matter, links and assets | richer project manifest and authoring |
| Jekyll | `_config.yml`, `.yaml`, `.toml` | YAML title/source and literal path exclusions, Markdown/front matter | TOML, glob exclusions, Liquid, includes/layouts, collections, defaults, date permalinks, Sass and Ruby plugins |
| Mintlify | `docs.json`, `mint.json` | JSON navigation, Markdown/front matter | MDX components, OpenAPI, hosted services, navigation hierarchy |
| Docusaurus | `docusaurus.config.*` | conventional `docs/`, Markdown/front matter | JS/TS config, sidebars, React/MDX, versions, locales and plugins |
| Astro Starlight | `astro.config.*` mentioning Starlight | `src/content/docs`, Markdown/front matter, public assets | executable config, content collections, Astro/MDX, plugins and sidebar policies |
| MkDocs | `mkdocs*.yml`, `.yaml` | `docs_dir`, `site_name`, flattened YAML nav, Markdown | extensions, macros, theme/plugin behavior and search |
| Sphinx | `conf.py` | adjacent Markdown | reStructuredText, MyST, toctrees, domains, autodoc and extensions |
| Hexo | `_config.yml` with Hexo/source-dir evidence | `source_dir`, title and Markdown/front matter | post/date routes, tag plugins, themes, templates, taxonomy and skip-render semantics |
| DocFX | `docfx.json` | conceptual Markdown and flattened root `toc.yml` | build include/exclude rules, YAML API pages, metadata extraction, xref maps and templates |
| Doxygen | `Doxyfile`, `doxyfile`, `Doxyfile.in` | nearby Markdown | configuration interpretation, source extraction, filters, symbols, XML and graph generation |

Discovery is heuristic. Configuration files are never executed, and no package manager or
external renderer is launched. Configured extensions and detected unsupported constructs
produce diagnostics. A project with only `.rst` files is refused rather than reported as
an empty successful wiki. Unsupported exclusion globs are refused rather than publishing
pages that the original project intended to exclude.

## Native document exports

`--format docx` and `--format odt` assemble the selected pages in project navigation order
through the existing shared HTML/document codecs. They preserve headings, formatted text,
tables, lists, task markers, decoded local images, external hyperlinks and internal bookmarks.
Page boundaries request page breaks. Source paths identify each section, and the project
title becomes document metadata. These are editable document packages, with no external
renderer or office application required to generate them.

Footnotes currently retain linked reference text rather than native footnote stories;
local PDF attachments retain their label rather than an embedded attachment. Each produces
a diagnostic and a partial result. Undecodable images also produce a diagnostic. Strict
mode refuses these cases before writing. Importer limit reports are surfaced as diagnostics;
oversized Markdown tables and nesting are refused before conversion. Task checkboxes are static `[x]` / `[ ]` markers.
HTML/CSS appearance is not preserved as a browser layout; pagination depends on fonts and
the document renderer. Native reader round trips cover the supported content contract;
LibreOffice/OpenOffice application interoperability and visual fidelity still require
separate qualification. PPTX/ODP project exports remain unimplemented.

## Commands and confinement

All entry points use the same registry:

```json
{"command":"wingen.discover","params":{"root":"G:\\repository"}}
{"command":"wingen.build","params":{"root":"G:\\repository","output":"G:\\output\\wiki.html","format":"wiki","options":{"docs_root":"docs","strict":true}}}
```

`wingen.capabilities` needs no filesystem access. Native filesystem commands are unavailable
in WASM. MCP still requires both `--automation-read-root` and `--automation-write-root`.
Directory traversal, configuration reads, content reads, asset reads and output writes use
the current engine policy, including canonical path checks. The local CLI is unrestricted
unless the host imposes automation roots. Inputs and assets must remain inside the selected
repository. Directory symlinks are skipped. As with the existing engine policy, this is not
a sandbox against another process racing filesystem changes.

Budgets: 20,000 enumerated entries, 24 directory levels, 8 MiB per file, 64 MiB source text,
2,000 pages, 64 MiB embedded assets and 128 MiB generated output. Narrow `--docs-root` for
large monorepos. Hidden folders and common dependency/build folders are skipped.

## Architecture and acceptance

`crates/wingen_docs` (L3) owns discovery, project interpretation, diagnostics, link/asset resolution
and portable rendering. It takes an `Access` policy from its caller. `docs-engine` supplies
the automation-root policy; `docs-cli wingen` delegates to those registered commands.
Generic Markdown, YAML and HTML parsing use established libraries; repository selection and
publishing policy stay in the application. No framework source, private repository content,
third-party fixture or template is copied into this implementation.

The original fixtures in `crates/wingen_docs/tests/it/main.rs` cover discovery, link relationships,
images, sanitization, navigation, exclusions/drafts, route conflicts, denied access, strict
refusal and existing-output preservation. The engine test exercises registered commands
under separate read/write roots. These tests do not certify the original frameworks.

The broader delivery gates are in [the integration roadmap](integration-roadmap.md).
The [native contracts milestone](wingen-contracts.md) adds typed configuration,
nested navigation, explicit MDX/directive subsets, local symbol references, DDB snapshots
and executable TypeScript/.NET/F#/PowerShell clients. Full framework grammars,
source extraction, editor/agent behavior, PPTX/ODP, and external-renderer qualification
remain open. Each capability stays partial until its own acceptance cases pass.

Configuration references used for compatibility interpretation:
[Jekyll](https://jekyllrb.com/docs/configuration/),
[Mintlify](https://www.mintlify.com/docs/organize/settings),
[Docusaurus](https://docusaurus.io/docs/sidebar),
[Starlight](https://starlight.astro.build/reference/configuration/),
[MkDocs](https://www.mkdocs.org/user-guide/configuration/),
[Sphinx](https://www.sphinx-doc.org/en/master/usage/configuration.html),
[Hexo](https://hexo.io/docs/configuration),
[DocFX](https://dotnet.github.io/docfx/reference/docfx-json-reference.html), and
[Doxygen](https://www.doxygen.nl/manual/config.html).

Dependency licenses and source locations are retained in
[the dependency notices](licenses/wingen.txt), `NOTICE` and `ATTRIBUTION.md`.
