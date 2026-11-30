# Layout test fonts

Layout unit tests use only the 13 font files already pinned under `assets/fonts/`: Source Sans 3,
Source Serif 4, Inter and JetBrains Mono, with their bundled styles. Family listings also include
legacy style names such as Inter Medium. They do not load installed fonts, user font preferences,
or the optional `CRAFT_FONTS_DIR` input. No download or extra font checkout is required.

Layout entry points (`layout`, `layout_para`, `layout_equation` and
`display::mark_text_width`) initialize the process-wide font database once in unit-test builds,
including when a single test is run by name. Tests that resolve fonts before calling a layout
entry point must first call `crate::test_fonts();`. The `docs-fonts/test-support`
development feature exposes the initializer; enabling the feature alone has no effect.
Initialization fails if an application database already exists, rather than replacing a database
whose faces may be in the shaping or math caches. Other test binaries and application builds
keep their normal font discovery behavior.

Uninstalled requested families use the normal substitution lists, restricted to this fixed set.
In particular, the default Aptos request resolves to Source Sans 3. These fonts are not Calibri
metric substitutes: Word measurements remain reference behavior, while fixture dimensions must
account for the pinned font's metrics. Do not recalibrate a fixture from the same layout behavior
it is meant to test. When changing a pagination fixture, check that undoing its original layout
fix still makes the regression test fail.

The fixed set does not cover every script or include an OpenType math font. Tests with an
existing unavailable-script guard still take that guard. Additional script or math font fixtures
belong in `storytold/craft-fonts`, with a reproducible test input before enabling them here.

Run the suite with `cargo test -p docs-layout`. The isolated font initialization regression
runs with `cargo test -p docs-fonts --features test-support --test fixed_test_fonts`.
`cargo xtask ci` also runs it through the layout crate's development dependency.

## Full workspace validation

The complete gate also exercises UI glyph coverage and multilingual proofing. Unlike the
fixed layout tests above, those cases need the external build inputs. This refactor uses
language data at `e56d26244bbac099bfd42e23fb12f78a4be418a7` (the revision in
`craft-i18n.rev`) and font data at `16bbfc3d451fad51971ca3f2a28c1e69e279b67c`.
These are build-input checkouts, not dependency-pin upgrades or bundled font files.

```powershell
$env:CRAFT_I18N_DIR = "G:\craft-i18n"
$env:CRAFT_FONTS_DIR = "G:\craft-fonts"
$env:RUST_TEST_THREADS = "1"
cargo xtask ci
```

Serial execution avoids overlap between fixtures that replace process-wide dictionaries
and language-pack state; it does not skip assertions. On Windows, token-file fixtures also
need an owner-only temporary directory: the MCP reader intentionally rejects files that
grant other accounts access. Select a dedicated private directory through the process's
`TEMP` and `TMP`; do not relax the token-reader policy or change a shared temporary directory.

If another process holds a generated test executable open, use a separate
`CARGO_TARGET_DIR` rather than terminating that process or deleting its build artifacts.
