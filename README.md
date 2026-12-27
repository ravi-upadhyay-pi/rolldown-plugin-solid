# rolldown-plugin-solid

SolidJS JSX/TSX compiler plugin and Buck2 macros (`solid_lib`, `solid_bundle`, `solid_dev`, `solid_test`) for `rules-rolldown`.

## How it works

1. Bundles `@babel/core`, `babel-preset-solid`, and `@babel/preset-typescript` from `third-party` into a single Node CJS compiler artifact (`//:compiler`).
2. Builds a custom `rules-rolldown` runner (`//:cli`) with a persistent-worker Rust `LibraryPlugin` (`solid`) that transforms `.tsx`/`.jsx` modules before Oxc runs.
3. Configures `tsrs` with `jsx: "preserve"` and `jsxImportSource: "solid-js"` for strict SolidJS typechecking.

## Usage

```starlark
load("@rolldown_plugin_solid//:defs.bzl", "solid_bundle", "solid_lib", "solid_test")

solid_lib(
    name = "app",
    srcs = ["app.tsx"],
    deps = ["@third_party//npm/solid-js:solid-js"],
)

solid_bundle(
    name = "dist",
    entry = ":app",
    minify = True,
)
```
