# wingen_docs language clients

Build the Rust executable first: `cargo build -p docs-cli`. All clients invoke the
same `docs-cli wingen` commands, preserve partial output (exit 2), and throw on other
nonzero exits. Set the executable path explicitly if it is not on PATH.

## TypeScript 7

```sh
cd sdk/typescript
npm ci --ignore-scripts
npm run build
```

```ts
import { Client } from './sdk/typescript/dist/index.js';
const client = new Client('/path/to/docs-cli');
const result = await client.build('./repository', './wiki.html', { strict: true });
console.log(result.data);
```

## .NET 11 and F#

Reference `sdk/dotnet/Wingen.Docs.csproj` or `sdk/fsharp/Wingen.FSharp.fsproj` from
your application. Both target `net11.0`; F# shares the .NET process transport.

```csharp
var client = new Wingen.Docs.Client("/path/to/docs-cli");
var report = await client.BuildAsync("./repository", "./index.ddb.json",
    new Wingen.Docs.BuildOptions(Format: "ddb", Strict: true));
```

```fsharp
let client = Wingen.FSharp.Client("/path/to/docs-cli")
let work = client.Build("./repository", "./wiki.html",
    options = Wingen.Docs.BuildOptions(Strict = true))
```

## PowerShell 7.5

```powershell
Import-Module ./sdk/powershell/Wingen.Docs.psd1
Invoke-WingenDocs build -Executable /path/to/docs-cli -Arguments @(
    './repository', './wiki.html', '--strict')
```

Available operations: capabilities, schemas, schema, validate, discover, build,
query. The .NET and TypeScript transports bound captured responses and support
cancellation; all transports impose a timeout. Local CLI calls have the caller's
filesystem rights. For confined agent automation, use the MCP server with both roots.

## Smoke qualification

After installing the TypeScript development dependencies, run:

```powershell
pwsh -NoProfile -File ./sdk/tests/run.ps1 -Executable ./target/debug/docs-cli.exe `
    -PowerShellExecutable /path/to/powershell-7.5/pwsh.exe
```

The runner generates original fixtures in a new temporary directory and retains
artifacts for inspection. It fails if the native executable or required toolchain is
missing. It covers complete/partial/strict results, schema validation, DDB search,
argument transport, output preservation, and async cancellation where exposed.
No tests are skipped to accommodate missing toolchains.

See [contract semantics and outstanding gaps](../docs/wingen-contracts.md).
