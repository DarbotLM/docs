# Native publishing milestone — 2026-11-30

Base: `d4461e018b51a4398336eadf057b66c7a49af4f7`. This change implements the first
repository-Markdown publishing workflow. It does not complete the broader
[integration roadmap](../integration-roadmap.md).

Delivered: a separate L3 project model, nine framework configuration detectors,
native Markdown/front-matter interpretation, bounded asset embedding and link resolution,
portable wiki/site/HTML-deck rendering, registered commands, CLI routing, strict refusal,
partial-conversion diagnostics and capability reporting. See [the contract](../wingen.md).

## Validation record

Windows, Rust/Cargo 1.100.0:

Commands below use the current `wingen_docs` package spelling. The original milestone
ran with the former package name, before the subsequent naming-only change.

- `cargo fmt --all --check` passed.
- `cargo clippy -p wingen_docs -p docs-engine -p docs-cli --all-targets --locked -- -D warnings` passed.
- `cargo test -p wingen_docs --locked`: nine behavior tests passed.
- `cargo test -p docs-cli --locked`: unit, document and process-integration suites passed;
  includes publication exit codes, strict refusal and existing-output preservation.
- `cargo test -p docs-engine --lib publishing_commands_obey_both_automation_roots --locked`
  passed through the real registry with separate input/output roots.
- `cargo xtask layers`: 20 crates, no violations.
- `cargo xtask wasm`: all 16 checked library crates passed, including `wingen_docs`.
- `cargo xtask assets`: all 404 tracked assets attributed.
- Three-page original fixture: strict wiki, site and HTML deck all built with one embedded SVG.
  Headless Edge checked every wiki fragment and 23 site links, loaded the embedded image,
  exercised Tab/Enter on the skip link and navigation, and found no desktop/mobile horizontal
  overflow. Desktop/mobile/light/dark/deck screenshots were inspected with their accessibility
  snapshots. Interactive desktop automation was unavailable; no screen-reader or native
  presentation-application qualification is claimed.
- Real-project probes: Starlight and Hexo configurations discovered. Starlight refused
  duplicate `.md`/`.mdx` routes without output. Hexo emitted 47 pages and 10 assets with
  137 explicit diagnostics: 85 remote assets, 35 sanitized-HTML pages, nine missing links,
  four template-tag cases and four unsupported settings. Private source/output is not
  included in this change.

## Broader suite remains red

The full changed-crate test command was run with `--no-fail-fast`. The publishing tests
and all engine integration-test binaries passed, but the engine unit suite had
1,647 passes and five failures. A detached checkout of the exact base was then tested:
1,646 passes and five failures. Four failures reproduced on both:

- `cmd::packs::tests::swiss_german_and_portugal_portuguese_keep_their_languages_rules`
- `sample::tests::samples_are_valid`
- `tests::typing::autocorrect_goes_on_after_bold_and_italic_marks`
- `tests::typing::autocorrect_options_change_what_typing_does`

The feature run additionally failed
`tests::refused_custom_dictionary_leaves_every_other_option_unchanged`; the base run
instead failed `tests::proofing_languages_survive_a_docx_round_trip`. The custom-dictionary
case passed when rerun alone on both trees. The differing proofing failures remain
unresolved; the missing optional language-data input and shared proofing state need separate
investigation. No tests were skipped, weakened or deleted. The other session continued
refactor follow-ups on main during this work; the comparison above uses the immutable base.

This milestone has not passed a complete workspace CI run or macOS/Linux runtime tests.
Original renderer builds, Office interchange, plugin execution, source editing, watcher
lifecycle and release packaging remain outside its acceptance claim.

## Follow-on implementation

1. Typed adapter settings and a navigation tree, with source locations and configuration
   selection for projects that have several renderer variants.
2. Explicit MDX/component/directive mappings, Jekyll templates/collections and
   reStructuredText/MyST, with loss diagnostics for each unsupported construct.
3. Native DOCX/ODT and PPTX/ODP project mappings using shared codecs and appropriate
   document/slide layout models; reopen and visually qualify generated files.
4. API-documentation symbols and cross-references for Sphinx, DocFX and Doxygen.
5. Original-toolchain build/preview adapters with bounded execution, diagnostics, cancellation,
   versions/locales and acceptance fixtures. Discovery alone never upgrades a capability to full.
