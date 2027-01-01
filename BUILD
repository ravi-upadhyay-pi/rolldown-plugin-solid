load("@rules_rolldown//:defs.bzl", "rolldown_bundle", "rolldown_lib", "rolldown_toolchain", "tsconfig")
load("@rules_rolldown//rules:runner.bzl", "plugin_deps")
load("@third_party//rust_rules:defs.bzl", "rust_library", "rust_test")
load(":defs.bzl", "SOLID_TSCONFIG", "extract_bundle_file", "solid_plugin")

_COMPILER_PKG = "@third_party_npm//npm/scopes/solidjs/compiler-wasm32-wasi/2.0.5:compiler-wasm32-wasi"
_PLUGIN_DEPS = plugin_deps([], "rolldown_plugin_solid", "")

# Node-targeted stdin/stdout JSON worker wrapping `@solidjs/compiler-wasm32-wasi`.
# Uses the stock toolchain so building `:compiler` cannot cycle back through `//:solid`.
rolldown_lib(
    name = "compiler_lib",
    srcs = ["compiler/main.ts"],
    platforms = ["node"],
    types = ["@third_party_npm//npm/scopes/types/node/24.19.5:node"],
    deps = [_COMPILER_PKG],
    _toolchain = "@rules_rolldown//rules:rolldown",
)

# Bundle the worker and its JS glue into one CJS file so the Rust plugin can run it via `node`.
rolldown_bundle(
    name = "compiler_bundle",
    entry = ":compiler_lib",
    format = "cjs",
    platform = "node",
    single_file = True,
    _toolchain = "@rules_rolldown//rules:rolldown",
)

# Expose the bundled CJS script as a single-file artifact for `rolldown_plugin(tools = ...)`.
alias(
    name = "compiler",
    actual = ":compiler_bundle[compiler_bundle.cjs]",
    visibility = ["PUBLIC"],
)

# Extract the WASI binary alongside `:compiler` because the JS bundle cannot inline the
# `.wasm` file that `@solidjs/compiler-wasm32-wasi` reads from disk at startup.
extract_bundle_file(
    name = "compiler_wasm",
    bundle = _COMPILER_PKG,
    filename = "compiler.wasm32-wasi.wasm",
    visibility = ["PUBLIC"],
)

# Default compiler options attached by `//:solid` and `solid_plugin()`.
tsconfig(
    name = "tsconfig",
    visibility = ["PUBLIC"],
    **SOLID_TSCONFIG
)

# Shared Rust library crate backing `//:solid` and any custom `solid_plugin()` targets.
rust_library(
    name = "solid_lib",
    srcs = ["plugin/solid_plugin.rs"],
    crate_root = "plugin/solid_plugin.rs",
    edition = "2024",
    visibility = ["PUBLIC"],
    deps = _PLUGIN_DEPS,
)

# Default DOM plugin target for adding directly to `rolldown_toolchain(plugins = [...])`.
solid_plugin(name = "solid")

# Rolldown toolchain exporting `//:solid` alongside the stock embedded type checker.
# Reuse `:toolchain_runner` as `stock_runner` so downstream repos carry one runner binary instead of two.
rolldown_toolchain(
    name = "toolchain",
    plugins = [":solid"],
    stock_runner = ":toolchain_runner",
    visibility = ["PUBLIC"],
)

rust_test(
    name = "solid_plugin_test",
    srcs = ["plugin/solid_plugin.rs"],
    crate_root = "plugin/solid_plugin.rs",
    edition = "2024",
    deps = _PLUGIN_DEPS,
)
