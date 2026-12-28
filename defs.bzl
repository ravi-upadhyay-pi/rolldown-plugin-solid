"""Public Buck2 plugin definitions, loaded as `//:defs.bzl`."""

load(
    "//buck2:defs.bzl",
    _SOLID_COMPILER = "SOLID_COMPILER",
    _SOLID_TS_OPTIONS = "SOLID_TS_OPTIONS",
    _SOLID_WASM = "SOLID_WASM",
    _extract_bundle_file = "extract_bundle_file",
    _solid_plugin = "solid_plugin",
)

SOLID_COMPILER = _SOLID_COMPILER
SOLID_TS_OPTIONS = _SOLID_TS_OPTIONS
SOLID_WASM = _SOLID_WASM
extract_bundle_file = _extract_bundle_file
solid_plugin = _solid_plugin
