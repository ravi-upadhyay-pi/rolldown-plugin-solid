"""Buck2 adapter for compiling SolidJS v2 JSX/TSX with rules-rolldown.

Add `@rolldown_plugin_solid//:solid` (or a target declared with `solid_plugin()`) to your
`rolldown_toolchain(plugins = [...])`, then pass it in `plugins = [...]` on `rolldown_lib` and
`rolldown_test` targets.
"""

load("@rules_rolldown//:defs.bzl", "rolldown_plugin")
load("//starlark:solid.bzl", "solid_options", _GENERATES = "GENERATES", _SOLID_TSCONFIG = "SOLID_TSCONFIG")

GENERATES = _GENERATES
SOLID_TSCONFIG = _SOLID_TSCONFIG

# Single-file Node CJS wrapper around `@solidjs/compiler-wasm32-wasi`.
SOLID_COMPILER = "@rolldown_plugin_solid//:compiler"
# Standalone WASI binary loaded by the Node compiler worker via `SOLID_COMPILER_WASM`.
SOLID_WASM = "@rolldown_plugin_solid//:compiler_wasm"
SOLID_PLUGIN_LIB = "@rolldown_plugin_solid//:solid_lib"
SOLID_RUNTIME_DEP = "@third_party_npm//npm/scopes/solidjs/web/2.0.6:web"
SOLID_DEFAULT_TSCONFIG = "@rolldown_plugin_solid//:tsconfig"

def solid_plugin(
        name,
        generate = "dom",
        hydratable = False,
        runtime_deps = [SOLID_RUNTIME_DEP],
        tsconfig = SOLID_DEFAULT_TSCONFIG,
        typings = [],
        visibility = ["PUBLIC"]):
    """Declares a `rules-rolldown` library plugin target that compiles SolidJS v2 JSX/TSX.

    Args:
      name: Target name.
      generate: Compiler output mode (`dom`, `ssr`, `universal`, or `dynamic`).
      hydratable: Whether to emit hydration-compatible output.
      runtime_deps: Runtime npm package targets imported by compiled JSX.
      tsconfig: Default `tsconfig` target for targets that attach this plugin without one.
      typings: Optional `.d.ts` files scoped to targets that attach this plugin.
      visibility: Targets that may use the plugin.
    """
    rolldown_plugin(
        name = name,
        impl = SOLID_PLUGIN_LIB,
        options = solid_options(generate = generate, hydratable = hydratable),
        plugin_name = "solid",
        runtime_deps = runtime_deps,
        tools = {
            "compiler": SOLID_COMPILER,
            "wasm": SOLID_WASM,
        },
        tsconfig = tsconfig,
        typings = typings,
        visibility = visibility,
    )

def _extract_file_impl(ctx):
    """Projects one file out of a directory-producing target into a single-file output."""
    return [DefaultInfo(default_output = ctx.attrs.bundle[DefaultInfo].default_outputs[0].project(ctx.attrs.filename))]

# Exposes one file from a directory artifact (e.g. an npm package output) as a standalone
# target that can be passed through `rolldown_plugin(tools = ...)`.
extract_bundle_file = rule(
    impl = _extract_file_impl,
    attrs = {
        "bundle": attrs.dep(),
        "filename": attrs.string(),
    },
)
