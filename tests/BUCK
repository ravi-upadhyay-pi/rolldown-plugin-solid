load("@rules_rolldown//:defs.bzl", "rolldown_bundle", "rolldown_lib", "rolldown_test")
load("//:defs.bzl", "solid_plugin")
load(":starlark_core_test.bzl", "check_starlark_core")

check_starlark_core()

_SOLID_JS = "@third_party_npm//npm/solid-js/2.0.6:solid-js"
_TESTING_LIBRARY = "@third_party_npm//npm/scopes/solidjs/testing-library/1.0.0-rc.2:testing-library"

# Plain `rolldown_lib` using `//:solid`; JSX tsconfig and `@solidjs/web` runtime_dep come from the plugin.
rolldown_lib(
    name = "counter",
    srcs = [
        "counter.module.css",
        "counter.tsx",
    ],
    exports = {".": "counter.tsx"},
    module_name = "@solid-test-fixture/counter",
    plugins = ["//:solid"],
    prebundle = True,
    deps = [_SOLID_JS],
)

# Plain `.ts` consumer without the Solid plugin; verifies plugin tsconfig/typings do not leak to dependents.
rolldown_lib(
    name = "plain_consumer",
    srcs = ["plain_consumer.ts"],
    deps = [":counter"],
)

# Verifies the prebundled Solid library bundles and minifies cleanly with `rolldown_bundle`.
rolldown_bundle(
    name = "counter_bundle",
    entry = ":counter",
    minify = True,
)

# Exercises TSX compilation, Solid v2 reactivity, and CSS module class toggling in `happy-dom`.
[
    rolldown_test(
        name = "counter_dom_test" + suffix,
        srcs = ["counter.test.tsx"],
        env = "happy-dom",
        force_raw = force_raw,
        plugins = ["//:solid"],
        deps = [
            ":counter",
            _SOLID_JS,
            _TESTING_LIBRARY,
        ],
    )
    for suffix, force_raw in {
        "": False,
        "_raw": True,
    }.items()
]

# Exercises real browser layout and computed CSS module styles in headless Chrome.
rolldown_test(
    name = "counter_browser_test",
    srcs = ["counter.browser.test.tsx"],
    env = "browser",
    plugins = ["//:solid"],
    deps = [
        ":counter",
        _SOLID_JS,
        _TESTING_LIBRARY,
    ],
)

# Custom SSR plugin reusing `//:solid_lib` from another package via `solid_plugin()`.
solid_plugin(
    name = "solid_ssr",
    generate = "ssr",
    hydratable = True,
    typings = ["ssr_marker.d.ts"],
)

rolldown_lib(
    name = "ssr_greeting",
    srcs = ["ssr_greeting.tsx"],
    platforms = ["node"],
    plugins = [":solid_ssr"],
)

rolldown_test(
    name = "ssr_counter_test",
    srcs = ["ssr_counter.test.tsx"],
    env = "node",
    plugins = [":solid_ssr"],
    deps = [":ssr_greeting"],
)

# Depends on `:ssr_greeting` without attaching `:solid_ssr`; confirms plugin typings stay scoped.
rolldown_lib(
    name = "ssr_untyped_consumer",
    srcs = ["ssr_untyped_consumer.ts"],
    platforms = ["node"],
    deps = [":ssr_greeting"],
)
