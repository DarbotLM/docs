#r "../dotnet/bin/Debug/net11.0/Wingen.Docs.dll"
#r "../fsharp/bin/Debug/net11.0/Wingen.FSharp.dll"
open System
open System.IO
open Wingen.Docs
let root = Environment.GetEnvironmentVariable("WINGEN_DOCS_FIXTURE")
let client = Wingen.FSharp.Client(Environment.GetEnvironmentVariable("WINGEN_DOCS_CLI"))
let run (work: System.Threading.Tasks.Task<'T>) = work.GetAwaiter().GetResult()
let check value = if not value then failwith "Native F# SDK assertion failed"
check ((run (client.Schemas())).Data.GetProperty("schemas").GetArrayLength() = 8)
let database = Path.Combine(root, "fsharp.ddb.json")
let result = run (client.Build(Path.Combine(root, "input"), database, options = BuildOptions(Format = "ddb", Strict = true)))
check (not result.Partial && File.Exists(database))
check ((run (client.Query(database, "needle"))).Data.GetProperty("total_documents").GetInt32() > 0)
check ((run (client.Build(Path.Combine(root, "partial"), Path.Combine(root, "fsharp-partial.html")))).Partial)
let refused = Path.Combine(root, "fsharp-refused.html")
try
    run (client.Build(Path.Combine(root, "partial"), refused, options = BuildOptions(Strict = true))) |> ignore
    failwith "Strict partial accepted"
with :? WingenException -> ()
check (not (File.Exists(refused)))
printfn "F# SDK native smoke passed"
