use anyhow::{Context, Result, anyhow, bail};
use rolldown_plugin_api::{HostContext, LibraryPlugin, Module, Registry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// Registers the `solid` library plugin with the `rules-rolldown` runner.
pub fn register(registry: &mut Registry) -> Result<()> {
    registry.library::<SolidPlugin>("solid")
}

/// Output mode forwarded to `@solidjs/compiler-wasm32-wasi`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Generate {
    #[default]
    Dom,
    Ssr,
    Universal,
    Dynamic,
}

/// Deserialized plugin configuration passed from `solid_plugin()` in `defs.weld`.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct SolidPlugin {
    #[serde(default)]
    generate: Generate,
    #[serde(default)]
    hydratable: bool,
}

/// NDJSON request payload written to the persistent Node compiler worker.
#[derive(Serialize)]
struct Request<'a> {
    path: &'a str,
    code: &'a str,
    generate: Generate,
    hydratable: bool,
}

/// NDJSON response payload read back from the persistent Node compiler worker.
#[derive(Deserialize)]
struct Response {
    code: Option<String>,
    error: Option<String>,
}

/// Separates compiler diagnostics (no respawn needed) from broken worker I/O (retry once).
#[derive(Debug)]
enum TransformError {
    Compiler(String),
    Worker(anyhow::Error),
}

/// Long-lived Node subprocess running the bundled Solid v2 WASI compiler over stdin/stdout.
struct Worker {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Worker {
    /// Spawns a Node worker with `SOLID_COMPILER_WASM` pointing to the staged WASI binary.
    fn spawn(node: &Path, compiler: &Path, wasm: &Path) -> Result<Self> {
        let mut child = Command::new(node)
            // Suppress Node's ExperimentalWarning for WASI so stderr stays clean.
            .arg("--no-warnings")
            .arg(compiler)
            .env("SOLID_COMPILER_WASM", wasm)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| {
                format!("starting SolidJS compiler `{} {}`", node.display(), compiler.display())
            })?;
        let stdin = child.stdin.take().ok_or_else(|| anyhow!("missing worker stdin"))?;
        let stdout =
            BufReader::new(child.stdout.take().ok_or_else(|| anyhow!("missing worker stdout"))?);
        Ok(Self { _child: child, stdin, stdout })
    }

    /// Sends one module over NDJSON and returns the compiled JSX output.
    fn transform(&mut self, request: &Request<'_>) -> Result<String, TransformError> {
        serde_json::to_writer(&mut self.stdin, request)
            .map_err(|error| TransformError::Worker(error.into()))?;
        self.stdin.write_all(b"\n").map_err(|error| TransformError::Worker(error.into()))?;
        self.stdin.flush().map_err(|error| TransformError::Worker(error.into()))?;
        let mut line = String::new();
        let read = self
            .stdout
            .read_line(&mut line)
            .map_err(|error| TransformError::Worker(error.into()))?;
        if read == 0 {
            return Err(TransformError::Worker(anyhow!(
                "SolidJS compiler worker exited unexpectedly while compiling {}",
                request.path
            )));
        }
        let response: Response = serde_json::from_str(&line)
            .with_context(|| format!("invalid response from SolidJS compiler for {}", request.path))
            .map_err(TransformError::Worker)?;
        if let Some(error) = response.error {
            return Err(TransformError::Compiler(format!(
                "SolidJS JSX transform failed for {}: {error}",
                request.path
            )));
        }
        response.code.ok_or_else(|| {
            TransformError::Worker(anyhow!("missing transformed code for {}", request.path))
        })
    }
}

type WorkerKey = (PathBuf, PathBuf, PathBuf);

/// Process-wide pool of warm Node workers keyed by `(node, compiler, wasm)` paths so WASI
/// startup is paid once per runner invocation.
fn workers() -> &'static Mutex<BTreeMap<WorkerKey, Worker>> {
    static WORKERS: OnceLock<Mutex<BTreeMap<WorkerKey, Worker>>> = OnceLock::new();
    WORKERS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

impl LibraryPlugin for SolidPlugin {
    fn files(&self) -> Vec<String> {
        // Only intercept JSX/TSX modules; plain `.ts`/`.js` files bypass the Node worker.
        vec!["**/*.tsx".into(), "**/*.jsx".into()]
    }

    fn transform(&self, ctx: &HostContext, module: &mut Module) -> Result<()> {
        let node =
            ctx.node().context("SolidJS compiler requires a Node.js binary on the toolchain")?;
        let compiler =
            ctx.tool("compiler").context("missing `compiler` tool for SolidJS plugin")?;
        let wasm = ctx.tool("wasm").context("missing `wasm` tool for SolidJS plugin")?;
        let key = (node.to_path_buf(), compiler.to_path_buf(), wasm.to_path_buf());
        let request = Request {
            path: &module.path,
            code: &module.code,
            generate: self.generate,
            hydratable: self.hydratable,
        };
        let mut pool = workers().lock().map_err(|_| anyhow!("SolidJS worker mutex poisoned"))?;
        let worker = match pool.entry(key.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(Worker::spawn(node, compiler, wasm)?),
        };
        match worker.transform(&request) {
            Ok(code) => {
                module.code = code;
                Ok(())
            }
            Err(TransformError::Compiler(message)) => bail!(message),
            Err(TransformError::Worker(first_error)) => {
                // If a pooled worker died mid-build, respawn once before surfacing the error.
                pool.remove(&key);
                let mut fresh = Worker::spawn(node, compiler, wasm)?;
                let retry = fresh.transform(&request);
                if !matches!(retry, Err(TransformError::Worker(_))) {
                    pool.insert(key, fresh);
                }
                module.code = resolve_retry(first_error, retry)?;
                Ok(())
            }
        }
    }
}

/// Surfaces compiler diagnostics from a retry instead of masking them behind the prior crash.
fn resolve_retry(
    first_error: anyhow::Error,
    retry: Result<String, TransformError>,
) -> Result<String> {
    match retry {
        Ok(code) => Ok(code),
        Err(TransformError::Compiler(message)) => bail!(message),
        Err(TransformError::Worker(_)) => Err(first_error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rolldown_plugin_api::BundleState;
    use serde_json::json;

    #[test]
    fn deserialize_empty_options_uses_defaults() {
        // Arrange: empty options object passed to the plugin factory.
        let options = json!({});

        // Act: deserialize the plugin configuration.
        let plugin: SolidPlugin = serde_json::from_value(options).unwrap();

        // Assert: DOM mode without hydration is selected by default.
        assert_eq!(plugin, SolidPlugin { generate: Generate::Dom, hydratable: false });
    }

    #[test]
    fn deserialize_custom_options_parses_fields() {
        // Arrange: valid SSR and hydration options.
        let options = json!({"generate": "ssr", "hydratable": true});

        // Act: deserialize the plugin configuration.
        let plugin: SolidPlugin = serde_json::from_value(options).unwrap();

        // Assert: explicit values are preserved.
        assert_eq!(plugin, SolidPlugin { generate: Generate::Ssr, hydratable: true });
    }

    #[test]
    fn deserialize_unknown_field_returns_error() {
        // Arrange: options containing a removed legacy field.
        let options = json!({"node": "node"});

        // Act: attempt to deserialize the plugin configuration.
        let result = serde_json::from_value::<SolidPlugin>(options);

        // Assert: unknown fields are rejected by `deny_unknown_fields`.
        assert!(result.is_err());
    }

    #[test]
    fn deserialize_invalid_generate_returns_error() {
        // Arrange: options with an unsupported output mode.
        let options = json!({"generate": "native"});

        // Act: attempt to deserialize the plugin configuration.
        let result = serde_json::from_value::<SolidPlugin>(options);

        // Assert: invalid output modes fail deserialization.
        assert!(result.is_err());
    }

    #[test]
    fn files_default_matches_tsx_and_jsx() {
        // Arrange: default plugin instance.
        let plugin = SolidPlugin { generate: Generate::Dom, hydratable: false };

        // Act: query the file globs handled by the plugin.
        let patterns = plugin.files();

        // Assert: only JSX and TSX modules are routed through the compiler worker.
        assert_eq!(patterns, vec!["**/*.tsx", "**/*.jsx"]);
    }

    #[test]
    fn transform_missing_node_returns_error() {
        // Arrange: host context with compiler tools but no Node.js binary.
        let plugin = SolidPlugin { generate: Generate::Dom, hydratable: false };
        let tools = BTreeMap::from([
            ("compiler".to_string(), PathBuf::from("compiler.cjs")),
            ("wasm".to_string(), PathBuf::from("compiler.wasm")),
        ]);
        let ctx = HostContext::new(None, tools, BundleState::default());
        let mut module = Module { path: "app.tsx".into(), code: "<div />".into() };

        // Act: transform the module without a toolchain Node binary.
        let error = plugin.transform(&ctx, &mut module).unwrap_err();

        // Assert: missing Node is reported clearly.
        assert!(error.to_string().contains("Node.js"), "unexpected error: {error}");
    }

    #[test]
    fn transform_missing_compiler_tool_returns_error() {
        // Arrange: host context with Node and wasm, but no `compiler` tool.
        let plugin = SolidPlugin { generate: Generate::Dom, hydratable: false };
        let tools = BTreeMap::from([("wasm".to_string(), PathBuf::from("compiler.wasm"))]);
        let ctx = HostContext::new(Some(PathBuf::from("node")), tools, BundleState::default());
        let mut module = Module { path: "app.tsx".into(), code: "<div />".into() };

        // Act: transform the module without the compiler script tool.
        let error = plugin.transform(&ctx, &mut module).unwrap_err();

        // Assert: missing compiler tool is reported clearly.
        assert!(error.to_string().contains("compiler"), "unexpected error: {error}");
    }

    #[test]
    fn transform_missing_wasm_tool_returns_error() {
        // Arrange: host context with Node and compiler, but no `wasm` tool.
        let plugin = SolidPlugin { generate: Generate::Dom, hydratable: false };
        let tools = BTreeMap::from([("compiler".to_string(), PathBuf::from("compiler.cjs"))]);
        let ctx = HostContext::new(Some(PathBuf::from("node")), tools, BundleState::default());
        let mut module = Module { path: "app.tsx".into(), code: "<div />".into() };

        // Act: transform the module without the WASI binary tool.
        let error = plugin.transform(&ctx, &mut module).unwrap_err();

        // Assert: missing wasm tool is reported clearly.
        assert!(error.to_string().contains("wasm"), "unexpected error: {error}");
    }

    #[test]
    fn resolve_retry_compiler_error_surfaces_diagnostic() {
        // Arrange: prior worker exited unexpectedly, and retry returned a JSX compiler error.
        let first_error = anyhow!("worker exited unexpectedly");
        let retry = Err(TransformError::Compiler("unexpected token".into()));

        // Act: resolve the retry outcome.
        let error = resolve_retry(first_error, retry).unwrap_err();

        // Assert: the compiler diagnostic is surfaced rather than masked by the first error.
        assert_eq!(error.to_string(), "unexpected token");
    }

    #[test]
    fn resolve_retry_worker_error_preserves_first_error() {
        // Arrange: both the initial worker and the respawned worker failed with I/O errors.
        let first_error = anyhow!("worker exited unexpectedly");
        let retry = Err(TransformError::Worker(anyhow!("broken pipe")));

        // Act: resolve the retry outcome.
        let error = resolve_retry(first_error, retry).unwrap_err();

        // Assert: the original worker failure is preserved.
        assert_eq!(error.to_string(), "worker exited unexpectedly");
    }
}
