"""Public Buck2 plugin definitions, loaded as `//:defs.bzl`."""

load(
    "//buck2:defs.bzl",
    _GENERATES = "GENERATES",
    _SOLID_COMPILER = "SOLID_COMPILER",
    _SOLID_DEFAULT_TSCONFIG = "SOLID_DEFAULT_TSCONFIG",
    _SOLID_PLUGIN_LIB = "SOLID_PLUGIN_LIB",
    _SOLID_RUNTIME_DEP = "SOLID_RUNTIME_DEP",
    _SOLID_TSCONFIG = "SOLID_TSCONFIG",
    _SOLID_WASM = "SOLID_WASM",
    _extract_bundle_file = "extract_bundle_file",
    _solid_plugin = "solid_plugin",
)

GENERATES = _GENERATES
SOLID_COMPILER = _SOLID_COMPILER
SOLID_DEFAULT_TSCONFIG = _SOLID_DEFAULT_TSCONFIG
SOLID_PLUGIN_LIB = _SOLID_PLUGIN_LIB
SOLID_RUNTIME_DEP = _SOLID_RUNTIME_DEP
SOLID_TSCONFIG = _SOLID_TSCONFIG
SOLID_WASM = _SOLID_WASM
extract_bundle_file = _extract_bundle_file
solid_plugin = _solid_plugin
