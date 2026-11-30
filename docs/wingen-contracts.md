# Native publishing contracts and SDKs

`wingen_docs` now accepts an explicit `wingen.json` project in addition to discovered
framework configurations. One Rust project model supplies wiki, site, HTML deck, DOCX,
ODT and documentation-database output. This milestone establishes contracts and working
subsets; it does **not** certify full compatibility with the source frameworks.

## Versioned contracts

Every contract has `{"schema_version":"1","spec":{...}}`. Unknown fields and unknown
versions are rejected. The eight JSON Schemas in [`schemas/wingen`](../schemas/wingen/)
use draft 2020-12 and are generated from the same Rust types used at runtime:

```sh
cargo run -p wingen_docs --example export_schemas -- schemas/wingen
docs-cli wingen schemas
docs-cli wingen schema wingen_docs
docs-cli wingen validate wingen_docs ./wingen.json
```

Runtime validation additionally checks relations such as unique symbols, declared default
editions, navigation depth and database edge endpoints. A schema-valid document is not
necessarily semantically valid; use `wingen validate` for both. Validation checks the
contract, not the existence of referenced files, installed compilers or framework parity.
Breaking contract changes require a new schema version.

| Contract | Current purpose and behavior |
|---|---|
| `wingen_docs` | Project title, content directory, exclusions, nested navigation and embedded module configuration |
| `wingen_webdocs` | Locale/version declarations, default selection, page filtering; HTML language attribute |
| `wingen_mdx` | Explicit component-name mappings to static sections/cards; unsupported expressions and behavior reported |
| `wingen_wiki` | Explicit reference labels and local JSON symbol inventories |
| `wingen_docswe` | Software-expert and workspace intent: toolchains, source roots, examples and agent actions |
| `wingen_templates` | Scalar variables, confined includes, single-slot layouts, scoped defaults and collections |
| `wingen_docfx` | Language-independent symbol IDs, domain/role declarations, signatures and source locations |
| `wingen_ddb` | Searchable document snapshots, SHA-256 content hashes, taxonomy, symbols and resolved link relationships |

Module contracts can be validated independently. To configure a build, place their `spec`
contents in the matching `wingen_docs.spec` member (`webdocs`, `mdx`, `wiki`, `docswe`,
`templates`, `docfx`). The database is generated output, not a project configuration member.
`wiki.inventories` loads version-one `wingen_docfx` contracts relative to the site root.
These are not DocFX YAML metadata files or Sphinx binary `objects.inv` inventories.

## Minimal native project

Create these original source files:

```text
repository/
  wingen.json
  docs/
    index.md
    guide.md
    _parts/intro.md
```

```json
{
  "schema_version": "1",
  "spec": {
    "title": "Engineering handbook",
    "content_dir": "docs",
    "navigation": [{"label": "Learn", "children": [
      {"label": "Start", "page": "index.md"},
      {"label": "Guide", "page": "guide.md"}
    ]}],
    "webdocs": {"locales": ["en", "fr"], "default_locale": "en"},
    "templates": {
      "variables": {"product": "Our engine"},
      "includes_dir": "_parts",
      "defaults": [{"path_prefix": "", "values": {"tags": ["handbook"]}}]
    },
    "wiki": {"references": {"getting-started": "guide.md"}}
  }
}
```

`index.md` can contain:

````markdown
# {{ product }}

{% include intro.md %}

```{note}
This content is shared by the native outputs.
```

See {ref}`getting-started`.
````

```sh
docs-cli wingen build ./repository ./handbook.html --strict
docs-cli wingen build ./repository ./handbook.docx --format docx --strict
docs-cli wingen build ./repository ./handbook.odt --format odt --strict
docs-cli wingen build ./repository ./index.ddb.json --format ddb --strict
docs-cli wingen query ./index.ddb.json engine
```

Every destination must be new. Non-strict builds return structured diagnostics and exit
code **2** when conversion is partial; strict builds refuse partial output before writing.
SDK callers must inspect `partial`/`Partial`, not merely whether a process returned JSON.

## Applied semantics and limits

- **Editions:** choose `--locale` and `--version`, or declared defaults. If several are
  declared without a default, selection is required. Front-matter `locale`/`version`
  filters pages before route collision checks. Unlabelled pages are shared. A build
  exports one selected edition; it does not generate an edition switcher or translations.
- **Templates:** includes use `{% include file %}` relative to `includes_dir`; MyST
  three-backtick `{include}` with an empty body and RST `.. include::` resolve beside
  the source file. Options are not supported. All reads remain inside the repository
  and automation roots. Included Markdown links must be content-root absolute or
  external until source-aware rebasing exists. Cycles/depth over 24 fail. Variables
  are declared string substitutions, including in code examples; expressions/filters
  are not executed. Layout files contain exactly one `{{ content }}` slot. Layouts
  and the include directory are excluded from published pages.
- **Collections:** ordered path-prefix defaults apply before explicit front matter;
  matching collections supply a name and optional permalink with `:collection`,
  `:path`, `:slug`. Tags, categories, collection and declared taxonomy fields are
  indexed in DDB. Date-based post routing, archives and taxonomy landing pages remain open.
  Routes resolve links; static output filenames remain stable page IDs.
- **Syntax:** selected MyST note/tip/warning/admonition, code and toctree blocks map to
  native content. Toctrees preserve groups and support caption/hidden; other options
  are diagnosed. RST headings, selected directives and roles map partially; every RST
  build explicitly reports `rst-subset`. Nested directive bodies/options are not a
  complete grammar. No Python extension or repository code runs.
- **References:** `(label)=` and `.. _label:` become named anchors. `{ref}`/`:ref:`,
  `{doc}`/`:doc:` and declared domain roles resolve to local pages/anchors through
  the shared link checker. Front-matter `uid` generates a document symbol. Duplicate
  IDs and conflicting references fail. Source locations use one-based line/column.
  Native navigation currently accepts page targets; fragment targets produce a diagnostic.
- **MDX:** whole-line paired component tags can map to static headings and linked
  sections/cards using literal `title`, `label`, `href`. Tabs/code groups and mapped
  admonitions report their missing interaction/styling. Self-closing or mismatched
  mapped tags are not supported. Imports, exports and expressions are never evaluated.
- **Database:** `ddb` exports a versioned JSON snapshot, not a transactional database
  server. Hashes cover normalized publishing Markdown, not original source bytes.
  Search is case-insensitive substring matching of document content/title/path and
  symbol UID/name/signature, with totals and at most 100 results per kind. The 8 MiB
  snapshot limit matches contract reads; oversized snapshots fail before writing.
- **Software expert/workspace:** toolchain profiles declare desired compiler and runtime
  versions independently. Inspect, validate, build and index are available through
  registered commands and the SDKs. These declarations do not launch an agent, compile
  examples or edit source. Requested extraction/examples and `propose_edit` produce
  explicit build diagnostics until implemented. No desktop documentation editor exists yet.

`base_path` other than `/` is currently diagnosed. Executable framework plugins,
full Liquid/JSX/React, Sphinx domains/autodoc/imported inventories, DocFX metadata
extraction, incremental database updates, editor transactions and PPTX/ODP remain
future milestones. See [the broader roadmap](integration-roadmap.md).

## Executable language bindings

[`sdk/`](../sdk/) contains local-process clients; the Rust engine is the source of
parsing/rendering behavior. Each launches `docs-cli wingen` with argument arrays and
no shell. TypeScript and .NET/F# expose async methods and cancellation; PowerShell
exposes a command wrapper and timeout. No package installation or network request
occurs inside the clients. The executable path is caller-selected and trusted.

The SDKs are source packages, not published npm/NuGet/PowerShell Gallery releases.
JSON results remain schema-driven; these clients do not embed a separate renderer or
claim compiler-level API extraction parity. See [SDK usage](../sdk/README.md).

Qualification on Windows: TypeScript **7.0.2** (Node **26.13.1**), .NET SDK
**11.0.100**, FSharp.Core **11.0.101**, and portable PowerShell **7.5.11** exercised
the real native CLI. PowerShell 7.5 has its own runtime; it is not a .NET 11 host.
Other operating systems and consumer toolchain versions still need qualification.
