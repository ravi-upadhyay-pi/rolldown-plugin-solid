import type * as NodeFs from "node:fs";
import type * as NodeWasi from "node:wasi";
import readline from "node:readline";

/** Subset of Solid v2 Oxc compiler options forwarded to `@solidjs/compiler-wasm32-wasi`. */
interface TransformOptions {
  filename?: string;
  moduleName?: string;
  generate?: "dom" | "ssr" | "universal" | "dynamic";
  hydratable?: boolean;
}

/** Minimal runtime surface exposed by `@solidjs/compiler-wasm32-wasi`. */
interface CompilerBinding {
  transform(code: string, options?: TransformOptions): { code: string };
}

/** One newline-delimited JSON request sent over stdin by the Rust `solid` plugin. */
interface TransformRequest {
  path: string;
  code: string;
  generate?: "dom" | "ssr" | "universal" | "dynamic";
  hydratable?: boolean;
}

/**
 * Loads `@solidjs/compiler-wasm32-wasi`, redirecting its `.wasm` lookup to
 * `SOLID_COMPILER_WASM` when running from the single-file CJS bundle.
 */
function loadCompiler(): CompilerBinding {
  // The NAPI-RS WASI glue preopens `/` by default, which fails under Landlock sandboxes that deny
  // opening host root; this compiler transforms source strings purely in memory over stdin/stdout.
  const wasi = require("node:wasi") as typeof NodeWasi;
  const OrigWASI = wasi.WASI;
  wasi.WASI = class extends OrigWASI {
    constructor(options?: NodeWasi.WASIOptions) {
      super(options ? { ...options, preopens: {} } : options);
    }
  } as typeof OrigWASI;
  const wasmPath = process.env.SOLID_COMPILER_WASM;
  if (!wasmPath) {
    try {
      return require("@solidjs/compiler-wasm32-wasi") as CompilerBinding;
    } finally {
      wasi.WASI = OrigWASI;
    }
  }
  // The NAPI-RS WASI glue resolves `compiler.wasm32-wasi.wasm` relative to `__dirname`, which
  // does not contain the `.wasm` file once bundled; intercept fs calls only while loading.
  const fs = require("node:fs") as typeof NodeFs;
  const isWasm = (target: unknown) =>
    typeof target === "string" && target.endsWith("compiler.wasm32-wasi.wasm");
  const origExists = fs.existsSync;
  const origRead = fs.readFileSync;
  fs.existsSync = ((target: Parameters<typeof origExists>[0]) =>
    isWasm(target) ? origExists(wasmPath) : origExists(target)) as typeof origExists;
  fs.readFileSync = ((target: Parameters<typeof origRead>[0], ...rest: unknown[]) =>
    (origRead as (...args: unknown[]) => unknown)(
      isWasm(target) ? wasmPath : target,
      ...rest,
    )) as typeof origRead;
  try {
    return require("@solidjs/compiler-wasm32-wasi") as CompilerBinding;
  } finally {
    fs.existsSync = origExists;
    fs.readFileSync = origRead;
    wasi.WASI = OrigWASI;
  }
}

const { transform } = loadCompiler();
const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });

// Process one NDJSON transform request per line and write a matching JSON response to stdout.
rl.on("line", (line) => {
  if (!line.trim()) return;
  try {
    const req = JSON.parse(line) as TransformRequest;
    const result = transform(req.code, {
      filename: req.path,
      // Solid v2 runtime helpers (`template`, `insert`, etc.) live in `@solidjs/web`.
      moduleName: "@solidjs/web",
      generate: req.generate ?? "dom",
      hydratable: req.hydratable ?? false,
    });
    process.stdout.write(`${JSON.stringify({ code: result.code })}\n`);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    process.stdout.write(`${JSON.stringify({ error: message })}\n`);
  }
});
rl.on("close", () => process.exit(0));
