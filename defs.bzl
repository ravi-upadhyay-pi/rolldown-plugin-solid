"""Public Buck2 rules and macros for compiling SolidJS TSX/JSX with rules-rolldown."""

load(
    "@rules_rolldown//:defs.bzl",
    "plugin",
    "rolldown_bundle",
    "rolldown_dev",
    "rolldown_lib",
    "rolldown_test",
)

SOLID_CLI = "@rolldown_plugin_solid//:cli"
SOLID_COMPILER = "@rolldown_plugin_solid//:compiler"
_SOLID_TS_OPTIONS = {
    "jsx": "preserve",
    "jsxImportSource": "solid-js",
}

def _extract_file_impl(ctx):
    out = ctx.actions.declare_output(ctx.attrs.filename)
    ctx.actions.run(
        cmd_args(
            "cp",
            cmd_args(ctx.attrs.bundle[DefaultInfo].default_outputs[0], format = "{}/" + ctx.attrs.filename),
            out.as_output(),
        ),
        category = "solid_extract_file",
    )
    return [DefaultInfo(default_output = out)]

extract_bundle_file = rule(
    impl = _extract_file_impl,
    attrs = {
        "bundle": attrs.dep(),
        "filename": attrs.string(),
    },
)

def _write_text_impl(ctx):
    out = ctx.actions.write(ctx.attrs.filename, ctx.attrs.content)
    return [DefaultInfo(default_output = out)]

_write_text = rule(
    impl = _write_text_impl,
    attrs = {
        "filename": attrs.string(),
        "content": attrs.string(),
    },
)

def solid_plugin(generate = "dom", hydratable = False, node = None):
    """Returns a `rules-rolldown` library plugin that compiles SolidJS JSX/TSX."""
    options = {
        "generate": generate,
        "hydratable": hydratable,
    }
    if node != None:
        options["node"] = node
    return plugin(
        "solid",
        inputs = {"compiler": SOLID_COMPILER},
        **options
    )

def _solid_typecheck(typecheck):
    if typecheck == False:
        return False
    if typecheck == True:
        return dict(_SOLID_TS_OPTIONS)
    return dict(_SOLID_TS_OPTIONS) | typecheck

def solid_lib(
        name,
        srcs,
        deps = [],
        plugins = [],
        typecheck = True,
        cli = SOLID_CLI,
        generate = "dom",
        hydratable = False,
        **kwargs):
    """Compiles a TypeScript/SolidJS library with `babel-preset-solid` and strict `tsrs` checking."""
    has_jsx = any([src.endswith(".tsx") or src.endswith(".jsx") for src in srcs if isinstance(src, str)])
    lib_plugins = ([solid_plugin(generate = generate, hydratable = hydratable)] if has_jsx else []) + list(plugins)
    rolldown_lib(
        name = name,
        srcs = srcs,
        deps = deps,
        plugins = lib_plugins,
        typecheck = _solid_typecheck(typecheck),
        cli = cli,
        **kwargs
    )

def solid_bundle(name, cli = SOLID_CLI, **kwargs):
    """Bundles an app that includes SolidJS libraries."""
    rolldown_bundle(name = name, cli = cli, **kwargs)

def solid_dev(name, cli = SOLID_CLI, **kwargs):
    """Serves a SolidJS app with hot reload."""
    rolldown_dev(name = name, cli = cli, **kwargs)

def solid_test(
        name,
        srcs,
        deps = [],
        associates = [],
        env = "happy-dom",
        cli = SOLID_CLI,
        **kwargs):
    """Runs SolidJS unit, happy-dom, or browser tests (supports both `.test.ts` and `.test.tsx`)."""
    has_jsx = any([src.endswith(".tsx") or src.endswith(".jsx") for src in srcs if isinstance(src, str)])
    if not has_jsx:
        rolldown_test(
            name = name,
            srcs = srcs,
            deps = deps,
            associates = associates,
            env = env,
            cli = cli,
            **kwargs
        )
        return
    test_files = [src for src in srcs if isinstance(src, str) and ".test." in src]
    module_name = "@solid-test/" + name
    exports = {"./case%d" % idx: path for idx, path in enumerate(test_files)}
    cases_name = name + "__cases"
    solid_lib(
        name = cases_name,
        srcs = srcs,
        module_name = module_name,
        exports = exports,
        deps = list(deps) + list(associates),
        platforms = ["browser"] if env == "browser" else ["node"],
        prebundle = True,
        typecheck = False,
        cli = cli,
    )
    entry_name = name + "__entry"
    imports = "\n".join(['import "%s/case%d";' % (module_name, idx) for idx in range(len(test_files))]) + "\n"
    _write_text(
        name = entry_name,
        filename = name + ".test.ts",
        content = imports,
    )
    rolldown_test(
        name = name,
        srcs = [":" + entry_name],
        deps = [":" + cases_name] + list(deps),
        associates = associates,
        env = env,
        cli = cli,
        **kwargs
    )
