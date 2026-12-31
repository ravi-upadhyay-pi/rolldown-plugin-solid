"""Load-time tests for the pure Starlark helpers in `//starlark:solid.bzl`."""

load("//starlark:solid.bzl", "GENERATES", "SOLID_TSCONFIG", "solid_options", "solid_options_error")

def _assert_eq(actual, expected, label):
    if actual != expected:
        fail("{}: expected {}, got {}".format(label, repr(expected), repr(actual)))

def _assert_contains(actual, expected_substring, label):
    if actual == None or expected_substring not in actual:
        fail("{}: expected error containing {}, got {}".format(label, repr(expected_substring), repr(actual)))

def check_starlark_core():
    """Verifies `GENERATES`, `SOLID_TSCONFIG`, `solid_options_error`, and `solid_options`."""
    _assert_eq(GENERATES, ["dom", "ssr", "universal", "dynamic"], "GENERATES")
    _assert_eq(SOLID_TSCONFIG, {"jsx": "preserve", "jsx_import_source": "@solidjs/web"}, "SOLID_TSCONFIG")
    _assert_eq(solid_options(), {"generate": "dom", "hydratable": False}, "default options")
    for mode in GENERATES:
        _assert_eq(solid_options_error(generate = mode, hydratable = True), None, "valid " + mode)
    _assert_eq(
        solid_options(generate = "ssr", hydratable = True),
        {"generate": "ssr", "hydratable": True},
        "custom options",
    )
    _assert_contains(solid_options_error(generate = "native"), "`generate` must be one of", "invalid generate")
    _assert_contains(solid_options_error(hydratable = "yes"), "`hydratable` must be a bool", "invalid hydratable")
