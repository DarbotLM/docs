# Native document publishing iteration — 2026-11-30

Built on `d8ee5787` and the separate `wingen_docs` naming change (`7ab24867`).
The worktree is now `G:\wingen_docs`. The CLI remains `docs-cli wingen`; registered
`wingen.*` command identifiers are compatible with the first milestone.

## Delivered

- Repository projects export editable DOCX and ODT through the existing shared HTML,
  document and OpenDocument codecs at the unchanged craft-libs revision.
- Headings, formatted text, tables, lists, static task markers, decoded local images,
  external hyperlinks and compact internal bookmarks survive native reader round trips.
- Each source page starts a document section with a page-break request. Project title
  metadata is retained. All reads and writes use the existing automation-root policy.
- Footnotes, linked attachments, image decoding loss and importer limits produce
  explicit diagnostics; strict mode refuses partial output before any file is created.
- Oversized Markdown tables and deeply nested content are refused before import.
- No Office installation, external renderer, network asset fetch or new dependency
  version is required. The application owns the project mapping, while shared codecs
  own parsing and file formats.

## Validation

Windows, Rust/Cargo 1.100.0:

- Formatting and Clippy for `wingen_docs`, `docs-engine` and `docs-cli` passed.
- All 12 publishing integration tests passed, including three document behavior tests.
- All 40 CLI unit tests, one document test and 28 process-integration tests passed.
- The registry test passed for DOCX/ODT creation inside permitted roots and refusal
  outside them. The complete engine unit suite passed 1,650 tests and failed two
  proofing tests; all engine integration suites passed, with one existing ignored
  measurement (`recovery_format::native_json_size_with_a_large_picture`).
- Layering: 20 crates passed. WASM: all 16 checked libraries passed. Attribution:
  all 404 tracked assets passed.
- An original two-page Markdown fixture generated both formats in strict mode. The
  DOCX structural validator passed without findings. Both pages of each format were
  rendered by the native document renderer; the corresponding PNG hashes matched,
  and the previews were inspected for headings, text, table, lists and image layout.

The two full-suite failures are:

- `cmd::packs::tests::swiss_german_and_portugal_portuguese_keep_their_languages_rules`
- `tests::proofing_languages_survive_a_docx_round_trip`

Both failures reproduced with the same assertions in a clean detached checkout of
fetched `main` at `d8ee5787`, using `cargo test -p docs-engine --lib languages --locked`
(nine passed, two failed). They therefore predate this export change. The temporary
baseline checkout was removed after verification.

No test was weakened, removed or newly ignored. The optional craft-i18n language data
was not configured in this environment. No full workspace CI, macOS/Linux runtime,
LibreOffice/OpenOffice application round trip or external rendering qualification is
claimed. Native reader/renderer checks do not certify compatibility with those applications.

## Next acceptance gates

1. Native footnote stories and attachment policy, followed by application round trips.
2. A presentation model with slide pagination, native text/tables/images and notes;
   PPTX and ODP writers, package checks and independent application rendering.
3. Typed framework settings, navigation hierarchy, explicit component/directive mapping,
   reStructuredText and API cross-references under the same diagnostic contract.

PPTX/ODP export and full original-framework behavior remain open. This iteration does
not change their capability claims.
