load("@rules_rolldown//:defs.bzl", "rolldown_bundle", "rolldown_cli", "rolldown_lib", "rolldown_toolchain")
load(":defs.bzl", "extract_bundle_file")

# Node-targeted stdin/stdout JSON worker wrapping `@solidjs/compiler-wasm32-wasi`.
rolldown_lib(
    name = "compiler_lib",
    srcs = ["compiler/main.ts"],
    platforms = ["node"],
    deps = [
        "@third_party//npm/scopes/solidjs/compiler-wasm32-wasi:compiler-wasm32-wasi",
    ],
)

# Bundle the worker and its JS glue into one CJS file so the Rust plugin can run it via `node`.
rolldown_bundle(
    name = "compiler_bundle",
    entry = ":compiler_lib",
    format = "cjs",
    platform = "node",
    single_file = True,
)

# Expose the bundled CJS script as a single-file artifact for `solid_plugin()` inputs.
extract_bundle_file(
    name = "compiler",
    bundle = ":compiler_bundle",
    filename = "compiler_bundle.cjs",
    visibility = ["PUBLIC"],
)

# Extract the WASI binary alongside `:compiler` because the JS bundle cannot inline the
# `.wasm` file that `@solidjs/compiler-wasm32-wasi` reads from disk at startup.
extract_bundle_file(
    name = "compiler_wasm",
    bundle = "@third_party//npm/scopes/solidjs/compiler-wasm32-wasi:compiler-wasm32-wasi",
    filename = "compiler.wasm32-wasi.wasm",
    visibility = ["PUBLIC"],
)

# Pure-Buck2 `rust_binary` runner with the Rust `solid` library plugin compiled in.
rolldown_cli(
    name = "cli",
    plugins = {"solid_plugin": "plugin/solid_plugin.rs"},
    visibility = ["PUBLIC"],
)

# Rolldown toolchain exporting `:cli` alongside the stock embedded type checker.
rolldown_toolchain(
    name = "solid",
    runner = ":cli",
    visibility = ["PUBLIC"],
)
