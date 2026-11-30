# docs

An open-source Rust word processor maintained in
[DarbotLM/docs](https://github.com/DarbotLM/docs). The desktop, command-line and WebAssembly
applications share a document engine, command registry, layout and rendering pipeline.

This project is derived from WordCraft by the ArtCraft Team and contributors. Original
copyrights, contributor credits and third-party licenses are preserved in
[LICENSE-MIT](LICENSE-MIT), [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
The upstream trademarked brand marks are not distributed with this fork.

**Project navigation:** [repository](https://github.com/DarbotLM/docs).
The website location is `https://darbotlm.github.io/docs/`; publishing that site is a
separate task. Discord and upstream product/community navigation have been removed.
Dependency source URLs and required license/provenance references remain intact.

## Current capabilities

- Create and edit documents with styles, paragraphs, tables, lists, images, references,
  comments, tracked changes and mail merge.
- Read and write DOCX; import legacy DOC; import/export ODT, RTF, HTML, Markdown, LaTeX
  and plain text; export PDF and page images.
- Operate through the desktop UI, `docs-cli`, a JSON control channel or the MCP server.
- Run natively on Windows, macOS and Linux/BSD, or build the browser application with Rust
  and WebAssembly.

The application remains **alpha**. Import/export support does not imply lossless handling
of every feature in every format. Existing HTML support converts supported markup into the
word-processing document model; it is not a browser-grade HTML/CSS/JavaScript editor.
See [the roadmap](ROADMAP.md), [known gaps](docs/gaps.md) and
[format coverage](docs/file-format-parity.md).

## Quick start

Requires Rust **1.95 or newer**, Cargo, Git and native build tools. Windows builds use the
MSVC Rust toolchain, Visual Studio Build Tools' **Desktop development with C++** workload
and a Windows SDK.

```powershell
git clone https://github.com/DarbotLM/docs.git
Set-Location docs
cargo run --locked --release -p docs -- --sample
cargo run --locked --release -p docs -- report.docx
cargo build --locked --release -p docs-cli
```

On Windows the CLI binary is `target\release\docs-cli.exe`. Add the output directory to
`PATH`, or invoke that binary directly for the examples below.

The app directories are `apps\docs`, `apps\docs-cli` and `apps\docs-web`; package names
are `docs`, `docs-cli`, `docs-web` and `docs-*`. Optional interface translations and
proofing data still use the existing Craft data formats, including `wordcraft.tsv`.

### Optional build inputs

`CRAFT_I18N_DIR` selects an absolute path to a language-data checkout at the revision in
`craft-i18n.rev`. `CRAFT_FONTS_DIR` selects an optional Craft font checkout. These are
separate inputs, not bundled source directories. Without language data the interface
falls back to English and proofing coverage is reduced.

```powershell
$env:CRAFT_I18N_DIR = "G:\craft-i18n"
git -C $env:CRAFT_I18N_DIR checkout (Get-Content .\craft-i18n.rev).Trim()
cargo run --locked --release -p docs -- --sample
```

Use this example only with an existing, intended data checkout. Pin the same language and
font inputs when comparing layout or proofing behavior across refactors.
Full workspace validation requires the pinned language checkout for multilingual
hyphenation/proofing cases; the English-only development fallback is not equivalent.
UI glyph and multilingual menu checks also require `CRAFT_FONTS_DIR`. See
[validation inputs](docs/testing.md#full-workspace-validation) for the recorded checkouts.

### Browser build

Install Trunk and the `wasm32-unknown-unknown` Rust target, then:

```powershell
rustup target add wasm32-unknown-unknown
Set-Location apps\docs-web
trunk serve
```

Open `http://127.0.0.1:8771/?sample` in a visible browser. This application build is
separate from publishing the project's GitHub Pages website.

## Command line and agents

```powershell
docs-cli convert report.docx report.pdf
docs-cli convert report.docx report.pdf --strict
docs-cli text report.docx
docs-cli inspect report.docx
docs-cli run --script job.json
docs-cli mcp --automation-read-root "G:\documents\input" --automation-write-root "G:\documents\output"
```

MCP requires both automation roots. It exposes document creation, inspection, command
execution, batching, rendering and saving. Bridging MCP to the running desktop app remains
refused until its control channel enforces the same file roots. See
[MCP documentation](docs/mcp.md) and [the control protocol](docs/control-protocol.md).

`convert --strict` for PDF/PNG and `render --strict` refuse incomplete output when glyphs
or pictures cannot be rendered: exit **3**, no output file, and a structured report on
standard error. Exit **1** indicates input or usage errors; exit **0** indicates success.
Rendering depends on the installed/pinned fonts. External document resources are not
implicitly fetched.

## Repository publishing with wingen.docs

The native publishing engine reads existing repository Markdown and assets and produces
a single-file HTML wiki, static website or scrolling HTML deck. Framework discovery covers
Jekyll, Mintlify, Docusaurus, Starlight, MkDocs, Sphinx, Hexo, DocFX and Doxygen; full framework
compatibility and project-to-Office exports remain in development.

```powershell
docs-cli wingen discover G:\repository
docs-cli wingen build G:\repository G:\output\wiki.html --docs-root docs --strict
```

Output paths must be new. Partial conversions carry diagnostics and exit 2; strict builds
refuse them before writing. See [wingen.docs usage and coverage](docs/wingen.md).

### docswe workplace and documentation agent

`wingen_docswe` now provides a versioned local knowledge graph for the `wingen_docs`
application in ac3 dotone: workspace/project identities, documents, sections, declared
symbols and provenance, artifacts, entropy findings and proposed doc SWE maintenance tasks.

```powershell
docs-cli wingen docswe inspect G:\repository --workspace-id ac3.dotone --project-id handbook
docs-cli wingen docswe plan G:\repository --workspace-id ac3.dotone --project-id handbook
```

The [docswe runtime contract](docs/docswe.md) covers accepted baselines, front matter,
registered commands/MCP and the repository documentation agent. Inspection/planning are
read-only and local; a separately authorized model host supplies generative editing.
Full Docusaurus/MDX, rustdoc, FastAPI, GitBook and other engine parity is **not** claimed.
`ac3.one/docs` is an intended product location, not a deployment performed by this runtime.

## Architecture

| Layer | Packages | Responsibility |
|---|---|---|
| L0 | `docs-geom` | Units and measurements |
| L1 | `docs-doc`, `docs-fonts`, `docs-proof` | Document model, shaping and proofing |
| L2 | `docs-layout`, `docs-docx`, `docs-docbin`, `docs-formats` | Pagination and document formats |
| L3 | `docs-render`, `docs-pdf`, `docs-wingen` | Page rendering, PDF and repository publishing |
| L4 | `docs-engine` | Sessions, undo, commands and feature catalog |
| L5 | `docs-mcp`, `docs-zotero` | Automation and citation integration |
| L6 | `docs-ui-egui` | Native document UI |
| Apps | `docs`, `docs-cli`, `docs-web` | Desktop, CLI and browser entry points |

`docs-proof` is an alias for the shared `craft-proof` dependency. The structural validation
package is `docs-validate`. See [architecture details](docs/architecture.md) and
[contributor instructions](AGENTS.md).

## Dependencies before refactoring

The dependency assessment below was recorded on **2026-11-30 (UTC)** against `aaaeff2b`.
The current rename changes local package identities, not third-party versions or Git pins.
These are upgrade candidates, **not applied or compatibility-qualified upgrades**. Recheck
the published releases and minimum Rust versions before implementation.

| Order | Family | Current baseline | Candidate / constraint |
|---|---|---|---|
| 1 | Compatible updates | `aes 0.9.3`, `sha2 0.11.1`, `zeroize 1.9.1`, `encoding_rs 0.8.42`, `wuff 0.2.9` | `0.9.4`, `0.11.2`, `1.9.2`, `0.8.44`, `0.2.10`, respectively; verify encrypted files, decoding and fonts |
| 1 | Logging and search | `log 0.4.34`, `regex 1.13.1`, `regex-automata 0.4.18`, `unicode-script 0.5.8` | `0.4.35`, `1.13.2`, `0.4.19`, `0.5.9` |
| 1 | Settings/build TOML | `toml 1.1.8+spec-1.1.0`, `toml_edit 0.25.15+spec-1.1.0` | `1.2.3+spec-1.1.0`, `0.25.21+spec-1.1.0`; preserve shared settings types |
| 1 | WASM bindings | `wasm-bindgen 0.2.129`, futures `0.4.79`, `js-sys` / `web-sys 0.3.106` | Move together to `0.2.130`, `0.4.80`, `0.3.107`; keep Trunk tooling compatible |
| 2 | Craft framework/PDF patches | Common pin `7097741460`; `craft-nightly` pin `1f6c3a21f8` | Align on one tested, merged revision in a dedicated migration; nightly is 384 commits ahead of the common pin |
| 2 | Fonts and shaping | `skrifa 0.47.0`, `harfrust 0.13.3`, `brotli-decompressor 5.0.3` | `0.50.0`, `0.16.2`, `6.4.1`; check shaping, WOFF2 limits, pagination and PDF text |
| 2 | Rasterizer | `vello_cpu 0.2.0` | `0.4.0`; compare native/WASM page images |
| 2 | Containers/XML | `zip 3.0.0`, `quick-xml 0.41.0`, `cfb 0.15.0` | `9.9.0`, `0.42.0`, `0.16.0`; check structural validation and hostile/legacy inputs |
| 3 | Native integration | `rfd 0.17.2`, `getrandom 0.3.4`, `zbus =5.19.0` | `0.18.0`, `0.4.3`, `6.5.0`; coordinate portal/accessibility types and target support |
| Hold | UI/windowing | Forked egui family `0.37.0` at `932a73b285`, winit `0.30.13` at `a517b3846e` | Registry versions already match; preserve fork patches and migrate with Craft |

The common Craft main head reviewed was `aa7e668ec6`, 977 commits ahead of the common
pin; it is not an automatic upgrade recommendation. Keep `craft-fonts-build` and all
Craft/PDF patches aligned. The PDF test dependencies also use patched Hayro versions
(`hayro-syntax 0.7.2`, `hayro-interpret 0.7.0`, `hayro-cmap 0.1.0`); coordinate their
`0.9.0` / `0.9.0` / `0.1.1` candidates with production PDF dependencies.

Inspect duplicate dependencies using `cargo tree -d` and reverse dependencies using
`cargo tree -i <name>@<version>`. The lockfile has multiple font, ZIP, XML and randomness
versions, two Craft revisions and two `winprint.rs` revisions. Do not force incompatible
consumers together. `serde`, `serde_json`, `chrono`, `image`, `kurbo`, `arboard` and
`winsafe` already matched stable releases in the assessment snapshot.

## Validation and release status

All inherited GitHub workflows and signing configuration are intentionally removed.
There is currently **no GitHub Actions CI, release or signing pipeline** in this repository.
Do not infer available installers, signing, notarization or an update feed from retained
packaging recipes. Dependency updates and new release automation are separate changes.

Run existing checks locally with pinned build inputs:

```powershell
cargo fmt --all --check
cargo xtask layers
cargo xtask assets
cargo xtask ci
```

`cargo xtask ci` runs formatting, clippy, workspace tests/doctests, translation and
language-data checks, asset attribution, dependency layering and the WASM check. Install
the WASM target first. For smaller changes use clippy/tests for affected packages, then
the relevant integration gates. The WASM gate does not replace a browser-app build.
Fixed-font guidance is in [docs/testing.md](docs/testing.md).

## Next implementation scope

The following are **planned, not complete**:

- Full HTML document creation, source/visual editing, supported CSS rendering, diagnostics
  and explicit round-trip fidelity reporting.
- Agent plugin **1.0**, with a defined host contract, document workflows, MCP integration,
  bounded permissions, installation, evaluation and release packaging.
- Documentation/wiki engine integrations for **Mintlify, Docusaurus, Astro Starlight,
  MkDocs, Sphinx, Hexo, DocFX, Doxygen, rustdoc, Adaptive Cards and Jekyll**, plus an
  extensible adapter contract for other popular engines.

Each engine needs an explicit feature contract, native build/preview integration, asset
and navigation handling, diagnostics and representative interoperability checks. A generic
Markdown/HTML conversion must not be presented as full engine support.

The [task-oriented integration roadmap](docs/integration-roadmap.md) also covers
`G:\doc_chunks`, `G:\adaptive-manifest-protocol` and `G:\embuddy`, including schema
compatibility, source provenance, local embeddings and separately validated repository
milestones. Those integrations are planned, not implemented by the application rename.

## License and credits

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the WordCraft contributors. DarbotLM maintains this
derived project; original authorship is not reassigned by renaming it.

Bundled fonts, icons, images and language material retain their individual licenses and
provenance. See [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md) and
[contributors](docs/contributors.md).
