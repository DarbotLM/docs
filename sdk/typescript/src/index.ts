import { execFile } from 'node:child_process';

export type SchemaName = 'wingen_docs' | 'wingen_webdocs' | 'wingen_mdx' | 'wingen_wiki' | 'wingen_docswe' | 'wingen_templates' | 'wingen_docfx' | 'wingen_ddb';
export type OutputFormat = 'wiki' | 'site' | 'deck' | 'docx' | 'odt' | 'ddb';
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export interface Result { exitCode: 0 | 2; partial: boolean; data: Json; stderr: string; }
export interface BuildOptions { format?: OutputFormat; docsRoot?: string; title?: string; engine?: string; locale?: string; version?: string; strict?: boolean; }
export class WingenError extends Error {
  constructor(message: string, public readonly exitCode?: number) { super(message); this.name = 'WingenError'; }
}

/** Local CLI transport. No shell, compiler invocation, package installation or network request. */
export class Client {
  constructor(readonly executable = 'docs-cli', readonly timeoutMs = 120_000) {}
  private invoke(args: string[], signal?: AbortSignal): Promise<Result> {
    return new Promise((resolve, reject) => {
      execFile(this.executable, ['wingen', ...args], { encoding: 'utf8', timeout: this.timeoutMs, maxBuffer: 16 * 1024 * 1024, windowsHide: true, signal }, (error, stdout, stderr) => {
        const code = error ? error.code : 0;
        if (code !== 0 && code !== 2) { reject(new WingenError(stderr || error?.message || 'Native command failed', typeof code === 'number' ? code : undefined)); return; }
        try { resolve({ exitCode: code, partial: code === 2, data: JSON.parse(stdout) as Json, stderr }); }
        catch { reject(new WingenError('Native command returned invalid JSON', code)); }
      });
    });
  }
  schemas(signal?: AbortSignal) { return this.invoke(['schemas'], signal); }
  capabilities(signal?: AbortSignal) { return this.invoke(['capabilities'], signal); }
  schema(name: SchemaName, signal?: AbortSignal) { return this.invoke(['schema', name], signal); }
  validate(name: SchemaName, path: string, signal?: AbortSignal) { return this.invoke(['validate', name, path], signal); }
  discover(root: string, signal?: AbortSignal) { return this.invoke(['discover', root], signal); }
  query(database: string, text: string, signal?: AbortSignal) { return this.invoke(['query', database, text], signal); }
  build(root: string, output: string, options: BuildOptions = {}, signal?: AbortSignal) {
    const args = ['build', root, output];
    for (const [flag, value] of [['format', options.format], ['docs-root', options.docsRoot], ['title', options.title], ['engine', options.engine], ['locale', options.locale], ['version', options.version]]) {
      if (value !== undefined) args.push(`--${flag}`, value);
    }
    if (options.strict) args.push('--strict');
    return this.invoke(args, signal);
  }
}
