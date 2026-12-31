"""Pure Starlark helpers for configuring the SolidJS v2 Rolldown plugin."""

# Valid output modes accepted by `@solidjs/compiler-wasm32-wasi`.
GENERATES = ["dom", "ssr", "universal", "dynamic"]

# Compiler options that preserve JSX for the Solid transform while typing against `@solidjs/web`.
SOLID_TSCONFIG = {
    "jsx": "preserve",
    "jsx_import_source": "@solidjs/web",
}

def solid_options_error(generate = "dom", hydratable = False):
    """Returns what is wrong with Solid plugin options, or `None`."""
    if generate not in GENERATES:
        return "`generate` must be one of %s, got %r" % (", ".join(GENERATES), generate)
    if type(hydratable) != "bool":
        return "`hydratable` must be a bool, got %r" % (hydratable,)
    return None

def solid_options(generate = "dom", hydratable = False):
    """Validates and returns serializable options for the Rust `solid` plugin."""
    error = solid_options_error(generate = generate, hydratable = hydratable)
    if error:
        fail(error)
    return {
        "generate": generate,
        "hydratable": hydratable,
    }
