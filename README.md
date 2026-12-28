# rolldown-plugin-solid

SolidJS v2 JSX/TSX compiler plugin (`solid_plugin`, `SOLID_TS_OPTIONS`) and `rolldown_toolchain` (`//:solid`) for `rules-rolldown`.

## How it works

1. Bundles `@solidjs/compiler-wasm32-wasi` (native Oxc Solid v2 JSX compiler) into a single Node CJS compiler artifact (`//:compiler`) paired with its WASI binary (`//:compiler_wasm`).
2. Builds a pure-Buck2 `rules-rolldown` runner (`//:cli`) with a persistent-worker Rust `LibraryPlugin` (`solid`) that transforms `.tsx`/`.jsx` modules before Oxc strips TypeScript types, and exports it through `rolldown_toolchain(name = "solid")`.
3. Exports `SOLID_TS_OPTIONS` (`jsx: "preserve"`, `jsxImportSource: "@solidjs/web"`) for callers to pass explicitly to `rolldown_lib(typecheck = ...)`.

## Layout

- `starlark/`: build-system-agnostic Starlark helpers (`SOLID_TS_OPTIONS`, `is_target_label`, `solid_plugin_spec`).
- `buck2/` and root `defs.bzl`: Buck2 adapter (`solid_plugin`, `extract_bundle_file`, compiler target constants), re-exported from `//:defs.bzl`.
- `compiler/` and `plugin/`: Node CJS wrapper around `@solidjs/compiler-wasm32-wasi` and the Rust `solid` `LibraryPlugin`.

## Usage

Select the Solid toolchain and hermetic Node.js binary once in `.buckconfig`:

```ini
[rolldown]
toolchain = rolldown_plugin_solid//:solid
node = third_party//node:node
```

Then configure plain `rolldown_lib`, `rolldown_bundle`, and `rolldown_test` targets:

```starlark
load("@rolldown_plugin_solid//:defs.bzl", "SOLID_TS_OPTIONS", "solid_plugin")
load("@rules_rolldown//:defs.bzl", "rolldown_bundle", "rolldown_lib", "rolldown_test")

rolldown_lib(
    name = "app",
    srcs = ["app.tsx"],
    plugins = [solid_plugin()],
    typecheck = SOLID_TS_OPTIONS,
    deps = [
        "@third_party//npm/scopes/solidjs/web:web",
        "@third_party//npm/solid-js:solid-js",
    ],
)

rolldown_bundle(
    name = "dist",
    entry = ":app",
    minify = True,
)

rolldown_test(
    name = "app_test",
    srcs = ["app.test.tsx"],
    env = "happy-dom",
    plugins = [solid_plugin()],
    deps = [
        ":app",
        "@third_party//npm/scopes/solidjs/testing-library:testing-library",
        "@third_party//npm/scopes/solidjs/web:web",
        "@third_party//npm/solid-js:solid-js",
    ],
)
```
