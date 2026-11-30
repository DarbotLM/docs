using Wingen.Docs;

var cli = Environment.GetEnvironmentVariable("WINGEN_DOCS_CLI") ?? throw new Exception("Missing CLI");
var root = Environment.GetEnvironmentVariable("WINGEN_DOCS_FIXTURE") ?? throw new Exception("Missing fixture");
var client = new Client(cli);
static void Check(bool value) { if (!value) throw new Exception("Native SDK assertion failed"); }
Check((await client.SchemasAsync()).Data.GetProperty("schemas").GetArrayLength() == 8);
Check((await client.ValidateAsync("wingen_docs", Path.Combine(root, "input", "wingen.json"))).Data.GetProperty("status").GetString() == "valid");
try { await client.ValidateAsync("wingen_docs", Path.Combine(root, "invalid.json")); throw new Exception("Invalid contract accepted"); }
catch (WingenException) { }
var output = Path.Combine(root, "dotnet.html");
Check(!(await client.BuildAsync(Path.Combine(root, "input"), output, new(Strict: true, Title: "café & $(no-shell)"))).Partial);
Check(File.Exists(output));
try { await client.BuildAsync(Path.Combine(root, "input"), output); throw new Exception("Overwrote output"); }
catch (WingenException) { }
var db = Path.Combine(root, "dotnet.ddb.json");
await client.BuildAsync(Path.Combine(root, "input"), db, new(Format: "ddb", Strict: true));
Check((await client.QueryAsync(db, "needle")).Data.GetProperty("total_documents").GetInt32() > 0);
Check((await client.BuildAsync(Path.Combine(root, "partial"), Path.Combine(root, "dotnet-partial.html"))).Partial);
var refused = Path.Combine(root, "dotnet-refused.html");
try { await client.BuildAsync(Path.Combine(root, "partial"), refused, new(Strict: true)); throw new Exception("Strict partial accepted"); }
catch (WingenException) { }
Check(!File.Exists(refused));
using var cancellation = new CancellationTokenSource(); cancellation.Cancel();
try { await client.SchemasAsync(cancellation.Token); throw new Exception("Cancellation ignored"); }
catch (OperationCanceledException) { }
Console.WriteLine(".NET SDK native smoke passed");
