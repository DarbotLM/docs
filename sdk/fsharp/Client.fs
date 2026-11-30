namespace Wingen.FSharp

open System.Threading
open Wingen.Docs

/// F# task-based API over the common native engine transport.
type Client(executable: string, ?timeoutMs: int) =
    let client = Wingen.Docs.Client(executable, defaultArg timeoutMs 120000)
    member _.Schemas(?token: CancellationToken) = client.SchemasAsync(defaultArg token CancellationToken.None)
    member _.Capabilities(?token: CancellationToken) = client.CapabilitiesAsync(defaultArg token CancellationToken.None)
    member _.Schema(name, ?token: CancellationToken) = client.SchemaAsync(name, defaultArg token CancellationToken.None)
    member _.Validate(name, path, ?token: CancellationToken) = client.ValidateAsync(name, path, defaultArg token CancellationToken.None)
    member _.Discover(root, ?token: CancellationToken) = client.DiscoverAsync(root, defaultArg token CancellationToken.None)
    member _.Query(database, text, ?token: CancellationToken) = client.QueryAsync(database, text, defaultArg token CancellationToken.None)
    member _.Build(root, output, ?options: BuildOptions, ?token: CancellationToken) =
        client.BuildAsync(root, output, defaultArg options (BuildOptions()), defaultArg token CancellationToken.None)
