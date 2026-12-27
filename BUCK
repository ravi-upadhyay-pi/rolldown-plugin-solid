load("@rules_rolldown//:defs.bzl", "rolldown_bundle", "rolldown_cli", "rolldown_lib")
load(":defs.bzl", "extract_bundle_file")

rolldown_lib(
    name = "compiler_lib",
    srcs = ["compiler/main.ts"],
    platforms = ["node"],
    deps = [
        "@third_party//npm/babel-preset-solid:babel-preset-solid",
        "@third_party//npm/scopes/babel/core:core",
        "@third_party//npm/scopes/babel/preset-typescript:preset-typescript",
    ],
)

rolldown_bundle(
    name = "compiler_bundle",
    entry = ":compiler_lib",
    format = "cjs",
    platform = "node",
    single_file = True,
)

extract_bundle_file(
    name = "compiler",
    bundle = ":compiler_bundle",
    filename = "compiler_bundle.cjs",
    visibility = ["PUBLIC"],
)

rolldown_cli(
    name = "cli",
    plugins = {"solid_plugin": "plugin/solid_plugin.rs"},
    visibility = ["PUBLIC"],
)
