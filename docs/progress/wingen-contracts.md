# Native publishing contract milestone

Eight version-one schemas now share Rust deserialization and generated JSON Schema.
The native project model applies nested navigation, selected editions, bounded
templates/includes, collection metadata, selected syntax mappings and local symbol
inventories across six outputs, including a searchable DDB snapshot. Registered
schema/validation/query commands obey the existing automation roots.

Executable TypeScript 7, .NET 11, F# and PowerShell 7.5 clients share the native CLI.
This is an initial framework subset, not full compatibility: RST remains partial;
interactive MDX, executable extensions, source extraction, editor/agent execution,
PPTX/ODP and external office application qualification remain open.

Implementation and acceptance details: [native contracts](../wingen-contracts.md).

Validation on Windows: 17 publishing tests and 69 CLI tests pass; changed-crate
Clippy with warnings denied, formatting, layering, asset attribution, and the
16-crate WASM check pass. All four language SDK smoke suites pass against the
native CLI, including PowerShell 7.5.11. Engine confinement and hostile-input
tests pass within the full engine library run (1,650 passed, two failed).
The two failures are the existing language-data-dependent
`swiss_german_and_portugal_portuguese_keep_their_languages_rules` and
`proofing_languages_survive_a_docx_round_trip`, previously reproduced on main
commit `d8ee5787`; no tests were weakened or skipped. The failing library suite
prevents Cargo from continuing the full engine integration suite in that run.
Full workspace CI, macOS/Linux SDK execution, browser accessibility and external
office application qualification were not completed for this milestone.
