import readline from "node:readline";
import { transformSync } from "@babel/core";
import solidPreset from "babel-preset-solid";
import tsPreset from "@babel/preset-typescript";

interface TransformRequest {
  path: string;
  code: string;
  generate?: "dom" | "ssr";
  hydratable?: boolean;
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });

rl.on("line", (line) => {
  if (!line.trim()) return;
  try {
    const req = JSON.parse(line) as TransformRequest;
    const isTs = req.path.endsWith(".ts") || req.path.endsWith(".tsx");
    const presets: unknown[] = [
      [solidPreset, { generate: req.generate ?? "dom", hydratable: req.hydratable ?? false }],
    ];
    if (isTs) {
      presets.push([tsPreset, { isTSX: true, allExtensions: true }]);
    }
    const result = transformSync(req.code, {
      filename: req.path,
      babelrc: false,
      configFile: false,
      sourceMaps: false,
      presets,
    });
    process.stdout.write(`${JSON.stringify({ code: result?.code ?? "" })}\n`);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    process.stdout.write(`${JSON.stringify({ error: message })}\n`);
  }
});
