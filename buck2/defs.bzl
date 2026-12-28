"""Buck2 adapter for compiling SolidJS v2 JSX/TSX with rules-rolldown.

Configure `[rolldown] toolchain = rolldown_plugin_solid//:solid` in `.buckconfig`, then pass
`solid_plugin()` and `SOLID_TS_OPTIONS` directly to plain `rolldown_lib`, `rolldown_bundle`, and
`rolldown_test` targets without wrapper macros.
"""

load("@rules_rolldown//:defs.bzl", "plugin")
load("//starlark:solid.bzl", "solid_plugin_spec", _SOLID_TS_OPTIONS = "SOLID_TS_OPTIONS")

# Single-file Node CJS wrapper around `@solidjs/compiler-wasm32-wasi`.
SOLID_COMPILER = "@rolldown_plugin_solid//:compiler"
# Standalone WASI binary loaded by the Node compiler worker via `SOLID_COMPILER_WASM`.
SOLID_WASM = "@rolldown_plugin_solid//:compiler_wasm"
SOLID_TS_OPTIONS = _SOLID_TS_OPTIONS

def solid_plugin(generate = "dom", hydratable = False, node = None):
    """Returns a `rules-rolldown` library plugin that compiles SolidJS v2 JSX/TSX.

    Pass the result in `plugins = [solid_plugin(...)]` on `rolldown_lib` or `rolldown_test`
    targets in a workspace using `[rolldown] toolchain = rolldown_plugin_solid//:solid`; Buck2
    stages `compiler`, `wasm`, and (when `[rolldown] node` or `node` is a Buck2 target) `node`
    as inputs and passes their paths to the Rust `solid` plugin.
    """
    if node == None:
        node = read_root_config("rolldown", "node", "") or None
    inputs, options = solid_plugin_spec(
        SOLID_COMPILER,
        SOLID_WASM,
        generate = generate,
        hydratable = hydratable,
        node = node,
    )
    return plugin(
        "solid",
        inputs = inputs,
        **options
    )

def _extract_file_impl(ctx):
    """Copies one file out of a directory-producing target into a single-file output."""
    out = ctx.actions.declare_output(ctx.attrs.filename)
    ctx.actions.run(
        cmd_args(
            "cp",
            cmd_args(ctx.attrs.bundle[DefaultInfo].default_outputs[0], format = "{}/" + ctx.attrs.filename),
            out.as_output(),
        ),
        category = "solid_extract_file",
    )
    return [DefaultInfo(default_output = out)]

# Exposes one file from a directory artifact (e.g. a bundle or npm package output) as a
# standalone target that can be passed through `plugin(inputs = ...)`.
extract_bundle_file = rule(
    impl = _extract_file_impl,
    attrs = {
        "bundle": attrs.dep(),
        "filename": attrs.string(),
    },
)
