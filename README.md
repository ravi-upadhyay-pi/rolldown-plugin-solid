# rolldown-plugin-solid

SolidJS v2 JSX/TSX compiler plugin (`//:solid`, `solid_plugin`) and standalone `rolldown_toolchain` (`//:toolchain`) for `rules-rolldown`.

## How it works

1. Bundles `@solidjs/compiler-wasm32-wasi` (native Oxc Solid v2 JSX compiler) into a single Node CJS script (`//:compiler`) paired with its WASI binary (`//:compiler_wasm`).
2. Builds a Rust `LibraryPlugin` (`//:solid_lib`) that maintains a warm Node worker pool keyed by `(node, compiler, wasm)` using `HostContext::node()` and `HostContext::tool(...)`, transforming `.tsx`/`.jsx` modules before Oxc strips TypeScript types.
3. Declares `//:solid` via `rolldown_plugin`, automatically supplying `tsconfig` (`jsx: "preserve"`, `jsx_import_source: "@solidjs/web"`), `runtime_deps` (`@solidjs/web`), and compiler tools (`tool_file_names`/`tool_files`) to targets that attach it.

## Layout

- `starlark/`: pure Weldlang plugin helpers (`GENERATES`, `SOLID_TSCONFIG`, `solid_options_error`, `solid_options`).
- `rules/` and root `defs.weld`: Weldlang adapter (`solid_plugin`, `extract_bundle_file`, target constants), re-exported from `//:defs.weld`.
- `compiler/` and `plugin/`: Node CJS wrapper around `@solidjs/compiler-wasm32-wasi` and the Rust `solid` `LibraryPlugin`.

## Usage

Add `@rolldown_plugin_solid//:solid` to your `rolldown_toolchain`, register `@third_party//:rust` and `@rolldown_plugin_solid//:toolchain` (or your own toolchain) in your root `BUILD`:

```weld
repo(
    name: "my_app",
    toolchains: [
        "@third_party//:rust",
        "@my_app//:toolchain",
    ],
)

load("@rules_rolldown//rules:defs.weld", rolldown)

rolldown.rolldown_toolchain(
    name: "toolchain",
    node: "@third_party//node:node",
    plugins: ["@rolldown_plugin_solid//:solid"],
    visibility: ["PUBLIC"],
)

rolldown.rolldown_npm_lib(
    name: "npm_solid_js",
    pkg: "@third_party_npm//npm/solid-js/2.0.6:solid-js",
)

rolldown.rolldown_npm_lib(
    name: "npm_solid_testing_library",
    pkg: "@third_party_npm//npm/scopes/solidjs/testing-library/1.0.0-rc.2:testing-library",
)

rolldown.rolldown_lib(
    name: "app",
    srcs: ["app.tsx"],
    plugins: ["@rolldown_plugin_solid//:solid"],
    deps: [":npm_solid_js"],
)

rolldown.rolldown_bundle(
    name: "dist",
    entry: ":app",
    minify: true,
)

rolldown.rolldown_test(
    name: "app_test",
    srcs: ["app.test.tsx"],
    env: "happy-dom",
    plugins: ["@rolldown_plugin_solid//:solid"],
    deps: [
        ":app",
        ":npm_solid_testing_library",
        ":npm_solid_js",
    ],
)
```

For SSR or hydration output, declare a custom plugin target with `solid_plugin()` and include it in your `rolldown_toolchain`:

```weld
load("@rolldown_plugin_solid//rules:defs.weld", solid_rules)

solid_rules.solid_plugin(
    name: "solid_ssr",
    generate: "ssr",
    hydratable: true,
)
```

## Development

```sh
weld build //...
weld test //...
```
