load("@rules_rolldown//rules:defs.weld", rolldown)
load("//rules:defs.weld", solid_rules)
load(":starlark_core_test.weld", core_test)

core_test.check_starlark_core()

const SOLID_JS = "//:npm_solid_js"
const TESTING_LIBRARY = "//:npm_solid_testing_library"

// Plain `rolldown_lib` using `//:solid`; JSX tsconfig and `@solidjs/web` runtime_dep come from the plugin.
rolldown.rolldown_lib(
    name: "counter",
    srcs: [
        "counter.module.css",
        "counter.tsx",
    ],
    exports: { ".": "counter.tsx" },
    module_name: "@solid-test-fixture/counter",
    plugins: ["//:solid"],
    prebundle: true,
    deps: [SOLID_JS],
)

// Plain `.ts` consumer without the Solid plugin; verifies plugin tsconfig/typings do not leak to dependents.
rolldown.rolldown_lib(
    name: "plain_consumer",
    srcs: ["plain_consumer.ts"],
    deps: [":counter"],
)

// Verifies the prebundled Solid library bundles and minifies cleanly with `rolldown_bundle`.
rolldown.rolldown_bundle(
    name: "counter_bundle",
    entry: ":counter",
    minify: true,
)

// Exercises TSX compilation, Solid v2 reactivity, and CSS module class toggling in `happy-dom`.
rolldown.rolldown_test(
    name: "counter_dom_test",
    srcs: ["counter.test.tsx"],
    env: "happy-dom",
    force_raw: false,
    plugins: ["//:solid"],
    deps: [
        ":counter",
        SOLID_JS,
        TESTING_LIBRARY,
    ],
)

rolldown.rolldown_test(
    name: "counter_dom_test_raw",
    srcs: ["counter.test.tsx"],
    env: "happy-dom",
    force_raw: true,
    plugins: ["//:solid"],
    deps: [
        ":counter",
        SOLID_JS,
        TESTING_LIBRARY,
    ],
)

// Exercises real browser layout and computed CSS module styles in headless Chrome.
rolldown.rolldown_test(
    name: "counter_browser_test",
    srcs: ["counter.browser.test.tsx"],
    env: "browser",
    plugins: ["//:solid"],
    deps: [
        ":counter",
        SOLID_JS,
        TESTING_LIBRARY,
    ],
)

// Custom SSR plugin reusing `//:solid_lib` from another package via `solid_plugin()`.
solid_rules.solid_plugin(
    name: "solid_ssr",
    generate: "ssr",
    hydratable: true,
    typings: ["ssr_marker.d.ts"],
)

rolldown.rolldown_lib(
    name: "ssr_greeting",
    srcs: ["ssr_greeting.tsx"],
    platforms: ["node"],
    plugins: [":solid_ssr"],
)

rolldown.rolldown_test(
    name: "ssr_counter_test",
    srcs: ["ssr_counter.test.tsx"],
    env: "node",
    plugins: [":solid_ssr"],
    deps: [":ssr_greeting"],
)

// Depends on `:ssr_greeting` without attaching `:solid_ssr`; confirms plugin typings stay scoped.
rolldown.rolldown_lib(
    name: "ssr_untyped_consumer",
    srcs: ["ssr_untyped_consumer.ts"],
    platforms: ["node"],
    deps: [":ssr_greeting"],
)
