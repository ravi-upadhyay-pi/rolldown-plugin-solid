"""Pure Starlark helpers for configuring the SolidJS v2 Rolldown plugin."""

# Type-checker options that preserve JSX syntax for the Solid compiler while resolving types from `@solidjs/web`.
SOLID_TS_OPTIONS = {
    "jsx": "preserve",
    "jsxImportSource": "@solidjs/web",
}

def is_target_label(value):
    """Returns True when `value` looks like a build target label (`//...` or `:...`)."""
    return "//" in value or value.startswith(":")

def solid_plugin_spec(compiler, wasm, generate = "dom", hydratable = False, node = None):
    """Splits Solid plugin settings into staged `inputs` and serializable `options`."""
    inputs = {"compiler": compiler, "wasm": wasm}
    options = {
        "generate": generate,
        "hydratable": hydratable,
    }
    if node != None:
        if is_target_label(node):
            inputs["node"] = node
        else:
            options["node"] = node
    return (inputs, options)
