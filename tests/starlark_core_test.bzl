"""Load-time tests for the pure Starlark helpers in `//starlark:solid.bzl`."""

load("//starlark:solid.bzl", "SOLID_TS_OPTIONS", "is_target_label", "solid_plugin_spec")

def _assert_eq(actual, expected, label):
    if actual != expected:
        fail("{}: expected {!r}, got {!r}".format(label, expected, actual))

def check_starlark_core():
    """Verifies `SOLID_TS_OPTIONS`, `is_target_label`, and `solid_plugin_spec`."""
    _assert_eq(SOLID_TS_OPTIONS, {"jsx": "preserve", "jsxImportSource": "@solidjs/web"}, "SOLID_TS_OPTIONS")
    _assert_eq(is_target_label("third_party//node:node"), True, "cell target label")
    _assert_eq(is_target_label("//tools:node"), True, "root target label")
    _assert_eq(is_target_label(":node"), True, "local target label")
    _assert_eq(is_target_label("node"), False, "command name")
    _assert_eq(is_target_label("/usr/bin/node"), False, "filesystem path")
    inputs, options = solid_plugin_spec("c", "w")
    _assert_eq(inputs, {"compiler": "c", "wasm": "w"}, "default inputs")
    _assert_eq(options, {"generate": "dom", "hydratable": False}, "default options")
    inputs, options = solid_plugin_spec("c", "w", node = "third_party//node:node")
    _assert_eq(inputs, {"compiler": "c", "wasm": "w", "node": "third_party//node:node"}, "cell node inputs")
    _assert_eq(options, {"generate": "dom", "hydratable": False}, "cell node options")
    inputs, options = solid_plugin_spec("c", "w", node = ":node")
    _assert_eq(inputs, {"compiler": "c", "wasm": "w", "node": ":node"}, "local node inputs")
    _assert_eq(options, {"generate": "dom", "hydratable": False}, "local node options")
    inputs, options = solid_plugin_spec("c", "w", node = "/usr/bin/node")
    _assert_eq(inputs, {"compiler": "c", "wasm": "w"}, "path node inputs")
    _assert_eq(options, {"generate": "dom", "hydratable": False, "node": "/usr/bin/node"}, "path node options")
    inputs, options = solid_plugin_spec("c", "w", generate = "ssr", hydratable = True, node = "node")
    _assert_eq(inputs, {"compiler": "c", "wasm": "w"}, "custom inputs")
    _assert_eq(options, {"generate": "ssr", "hydratable": True, "node": "node"}, "custom options")
