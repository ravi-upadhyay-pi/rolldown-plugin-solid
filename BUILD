repo(
    name: "rolldown_plugin_solid",
    toolchains: [
        "@third_party//:rust",
        "@rolldown_plugin_solid//:toolchain",
    ],
)

local_repo(
    name: "rolldown_plugin_solid",
    path: ".",
)

git_dep(
    name: "weld_rules",
    url: "https://github.com/ravi-upadhyay-pi/weld.git",
    rev: "caa08e435bed3a06bd575de8087b2d8ecf0262e7",
)

git_dep(
    name: "rules_rolldown",
    url: "https://github.com/ravi-upadhyay-pi/rules-rolldown.git",
    rev: "52ec9eff0e84539583e7ad17c810d6b8c4108b75",
)

git_dep(
    name: "third_party",
    url: "https://github.com/ravi-upadhyay-pi/third-party.git",
    rev: "00cd2aa540692bfc2ab4807b925be01a0069388d",
)

git_dep(
    name: "third_party_npm",
    url: "https://github.com/ravi-upadhyay-pi/third-party-npm.git",
    rev: "97dc4bc185fb188377014ca30f2089bd39c455ef",
)

load("@rules_rolldown//rules:defs.weld", rolldown)
load("@weld_rules//rules/rust:defs.weld", rust)
load("//rules:defs.weld", solid_rules)

const COMPILER_PKG = "@third_party_npm//npm/scopes/solidjs/compiler-wasm32-wasi/2.0.5:compiler-wasm32-wasi"
const PLUGIN_DEPS = rolldown.plugin_deps([])

// Wrap native `NpmPackageInfo` targets as zero-action `RolldownInfo` deps.
rolldown.rolldown_npm_lib(name: "npm_solid_compiler", pkg: COMPILER_PKG, visibility: ["PUBLIC"])
rolldown.rolldown_npm_lib(name: "npm_types_node", pkg: "@third_party_npm//npm/scopes/types/node/24.19.5:node", visibility: ["PUBLIC"])
rolldown.rolldown_npm_lib(name: "npm_solid_web", pkg: "@third_party_npm//npm/scopes/solidjs/web/2.0.6:web", visibility: ["PUBLIC"])
rolldown.rolldown_npm_lib(name: "npm_solid_js", pkg: "@third_party_npm//npm/solid-js/2.0.6:solid-js", visibility: ["PUBLIC"])
rolldown.rolldown_npm_lib(name: "npm_solid_testing_library", pkg: "@third_party_npm//npm/scopes/solidjs/testing-library/1.0.0-rc.2:testing-library", visibility: ["PUBLIC"])

// Node-targeted stdin/stdout JSON worker wrapping `@solidjs/compiler-wasm32-wasi`.
// Uses the stock toolchain so building `:compiler` cannot cycle back through `//:solid`.
rolldown.rolldown_lib(
    name: "compiler_lib",
    srcs: ["compiler/main.ts"],
    platforms: ["node"],
    types: [":npm_types_node"],
    deps: [":npm_solid_compiler"],
    tc: "@rules_rolldown//rules:rolldown",
)

// Bundle the worker and its JS glue into one CJS file so the Rust plugin can run it via `node`.
rolldown.rolldown_bundle(
    name: "compiler_bundle",
    entry: ":compiler_lib",
    format: "cjs",
    platform: "node",
    single_file: true,
    tc: "@rules_rolldown//rules:rolldown",
)

// Expose the bundled CJS script as a single-file artifact for `rolldown_plugin(tool_files: ...)`.
alias(
    name: "compiler",
    actual: ":compiler_bundle[compiler_bundle.cjs]",
    visibility: ["PUBLIC"],
)

// Extract the WASI binary alongside `:compiler` because the JS bundle cannot inline the
// `.wasm` file that `@solidjs/compiler-wasm32-wasi` reads from disk at startup.
solid_rules.extract_bundle_file(
    name: "compiler_wasm",
    bundle: ":npm_solid_compiler",
    filename: "compiler.wasm32-wasi.wasm",
    visibility: ["PUBLIC"],
)

// Default compiler options attached by `//:solid` and `solid_plugin()`.
rolldown.tsconfig(
    name: "tsconfig",
    jsx: solid_rules.SOLID_TSCONFIG.jsx,
    jsx_import_source: solid_rules.SOLID_TSCONFIG.jsx_import_source,
    visibility: ["PUBLIC"],
)

// Shared Rust library crate backing `//:solid` and any custom `solid_plugin()` targets.
rust.library(
    name: "solid_lib",
    root: "plugin/solid_plugin.rs",
    edition: "2024",
    deps: PLUGIN_DEPS,
    visibility: ["PUBLIC"],
)

// Default DOM plugin target for adding directly to `rolldown_toolchain(plugins: [...])`.
solid_rules.solid_plugin(name: "solid")

// Rolldown toolchain exporting `//:solid` alongside the stock embedded type checker.
// Reuse `:toolchain_runner` as `stock_runner` so downstream repos carry one runner binary instead of two.
rolldown.rolldown_toolchain(
    name: "toolchain",
    node: "@third_party//node:node",
    plugins: [":solid"],
    stock_runner: ":toolchain_runner",
    visibility: ["PUBLIC"],
)

rust.test(
    name: "solid_plugin_test",
    root: "plugin/solid_plugin.rs",
    edition: "2024",
    deps: PLUGIN_DEPS,
)
