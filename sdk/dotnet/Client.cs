using System.Diagnostics;
using System.Text;
using System.Text.Json;

namespace Wingen.Docs;

public sealed record Result(int ExitCode, JsonElement Data, string Stderr) { public bool Partial => ExitCode == 2; }
public sealed record BuildOptions(string Format = "wiki", string? DocsRoot = null, string? Title = null, string? Engine = null, string? Locale = null, string? Version = null, bool Strict = false);
public sealed class WingenException(string message, int? exitCode = null) : Exception(message) { public int? ExitCode { get; } = exitCode; }

/// <summary>Argument-safe local transport shared by .NET and F# clients.</summary>
public sealed class Client(string executable = "docs-cli", int timeoutMs = 120000)
{
    private static async Task<string> ReadBoundedAsync(StreamReader reader, CancellationToken token)
    {
        var result = new StringBuilder();
        var buffer = new char[8192];
        int read;
        while ((read = await reader.ReadAsync(buffer.AsMemory(), token)) != 0)
        {
            if (result.Length + read > 8 * 1024 * 1024) throw new WingenException("Native response exceeds the transport limit");
            result.Append(buffer, 0, read);
        }
        return result.ToString();
    }

    private async Task<Result> InvokeAsync(IEnumerable<string> args, CancellationToken cancellationToken)
    {
        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        timeout.CancelAfter(timeoutMs);
        var start = new ProcessStartInfo(executable) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true, StandardOutputEncoding = Encoding.UTF8, StandardErrorEncoding = Encoding.UTF8 };
        start.ArgumentList.Add("wingen");
        foreach (var arg in args) start.ArgumentList.Add(arg);
        using var process = Process.Start(start) ?? throw new WingenException("Could not start native engine");
        try
        {
            var output = ReadBoundedAsync(process.StandardOutput, timeout.Token);
            var errors = ReadBoundedAsync(process.StandardError, timeout.Token);
            var wait = process.WaitForExitAsync(timeout.Token);
            // A failed reader must terminate the process promptly, even when it is blocked writing.
            while (!output.IsCompleted || !errors.IsCompleted || !wait.IsCompleted)
            {
                var pending = new Task[] { output, errors, wait }.Where(t => !t.IsCompleted).ToArray();
                if (output.IsFaulted || errors.IsFaulted || wait.IsFaulted) break;
                if (pending.Length == 0) break;
                await Task.WhenAny(pending);
            }
            if (output.IsFaulted) await output;
            if (errors.IsFaulted) await errors;
            await wait;
            var stderr = await errors;
            var stdout = await output;
            if (process.ExitCode is not (0 or 2)) throw new WingenException(stderr, process.ExitCode);
            using var document = JsonDocument.Parse(stdout);
            return new Result(process.ExitCode, document.RootElement.Clone(), stderr);
        }
        catch
        {
            if (!process.HasExited) process.Kill(entireProcessTree: true);
            throw;
        }
    }

    public Task<Result> SchemasAsync(CancellationToken token = default) => InvokeAsync(["schemas"], token);
    public Task<Result> CapabilitiesAsync(CancellationToken token = default) => InvokeAsync(["capabilities"], token);
    public Task<Result> SchemaAsync(string name, CancellationToken token = default) => InvokeAsync(["schema", name], token);
    public Task<Result> ValidateAsync(string name, string path, CancellationToken token = default) => InvokeAsync(["validate", name, path], token);
    public Task<Result> DiscoverAsync(string root, CancellationToken token = default) => InvokeAsync(["discover", root], token);
    public Task<Result> QueryAsync(string database, string text, CancellationToken token = default) => InvokeAsync(["query", database, text], token);
    public Task<Result> BuildAsync(string root, string output, BuildOptions? options = null, CancellationToken token = default)
    {
        options ??= new();
        var args = new List<string> { "build", root, output, "--format", options.Format };
        foreach (var (flag, value) in new[] { ("docs-root", options.DocsRoot), ("title", options.Title), ("engine", options.Engine), ("locale", options.Locale), ("version", options.Version) })
            if (value is not null) { args.Add("--" + flag); args.Add(value); }
        if (options.Strict) args.Add("--strict");
        return InvokeAsync(args, token);
    }
}
