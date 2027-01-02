use anyhow::{Context, Result, anyhow, bail};
use rolldown_plugin_api::{HostContext, LibraryPlugin, Module, Registry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::thread;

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
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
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
        Ok(Self { child, stdin: Some(stdin), stdout })
    }

    /// Sends one module over NDJSON and returns the compiled JSX output.
    fn transform(&mut self, request: &Request<'_>) -> Result<String, TransformError> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| TransformError::Worker(anyhow!("worker stdin already closed")))?;
        serde_json::to_writer(&mut *stdin, request)
            .map_err(|error| TransformError::Worker(error.into()))?;
        stdin.write_all(b"\n").map_err(|error| TransformError::Worker(error.into()))?;
        stdin.flush().map_err(|error| TransformError::Worker(error.into()))?;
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

const MAX_POOL_WORKERS: usize = 4;

type WorkerKey = (PathBuf, PathBuf, PathBuf);

struct PoolState<W> {
    idle: Vec<W>,
    active: usize,
}

/// Bounded pool that releases its lock while workers execute IPC transforms.
struct WorkerPool<W> {
    max: usize,
    state: Mutex<PoolState<W>>,
    ready: Condvar,
}

struct Lease<W> {
    pool: Arc<WorkerPool<W>>,
    worker: Option<W>,
}

impl<W> Lease<W> {
    fn worker_mut(&mut self) -> &mut W {
        self.worker.as_mut().expect("leased worker missing")
    }

    fn discard(mut self) {
        self.worker = None;
    }
}

impl<W> Drop for Lease<W> {
    fn drop(&mut self) {
        let mut state = self.pool.state.lock().unwrap_or_else(PoisonError::into_inner);
        match self.worker.take() {
            Some(worker) => state.idle.push(worker),
            None => state.active -= 1,
        }
        self.pool.ready.notify_one();
    }
}

impl<W> WorkerPool<W> {
    fn new(max: usize) -> Arc<Self> {
        Arc::new(Self {
            max: max.max(1),
            state: Mutex::new(PoolState { idle: Vec::new(), active: 0 }),
            ready: Condvar::new(),
        })
    }

    fn acquire(self: &Arc<Self>, spawn: impl FnOnce() -> Result<W>) -> Result<Lease<W>> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(worker) = state.idle.pop() {
                return Ok(Lease { pool: Arc::clone(self), worker: Some(worker) });
            }
            if state.active < self.max {
                state.active += 1;
                drop(state);
                match spawn() {
                    Ok(worker) => return Ok(Lease { pool: Arc::clone(self), worker: Some(worker) }),
                    Err(error) => {
                        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                        state.active -= 1;
                        self.ready.notify_one();
                        return Err(error);
                    }
                }
            }
            state = self.ready.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

fn max_workers() -> usize {
    thread::available_parallelism().map_or(1, |count| count.get().min(MAX_POOL_WORKERS))
}

/// Process-wide pools of warm Node workers keyed by `(node, compiler, wasm)` paths so WASI
/// startup is amortized across transforms without serializing concurrent libraries.
fn pool_for(key: WorkerKey) -> Arc<WorkerPool<Worker>> {
    static POOLS: OnceLock<Mutex<BTreeMap<WorkerKey, Arc<WorkerPool<Worker>>>>> = OnceLock::new();
    let mut pools = POOLS
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    Arc::clone(pools.entry(key).or_insert_with(|| WorkerPool::new(max_workers())))
}

impl LibraryPlugin for SolidPlugin {
    fn is_per_file(&self) -> bool {
        true
    }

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
        let pool = pool_for((node.to_path_buf(), compiler.to_path_buf(), wasm.to_path_buf()));
        let request = Request {
            path: &module.path,
            code: &module.code,
            generate: self.generate,
            hydratable: self.hydratable,
        };
        let mut lease = pool.acquire(|| Worker::spawn(node, compiler, wasm))?;
        match lease.worker_mut().transform(&request) {
            Ok(code) => {
                module.code = code;
                Ok(())
            }
            Err(TransformError::Compiler(message)) => bail!(message),
            Err(TransformError::Worker(first_error)) => {
                // If a pooled worker died mid-build, drop it and respawn once before failing.
                lease.discard();
                let mut fresh = pool.acquire(|| Worker::spawn(node, compiler, wasm))?;
                let retry = fresh.worker_mut().transform(&request);
                if matches!(retry, Err(TransformError::Worker(_))) {
                    fresh.discard();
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

    #[test]
    fn worker_pool_discard_releases_slot_and_reuses_healthy_worker() {
        // Arrange: a pool capped at 1 worker and a monotonic spawn counter.
        let pool = WorkerPool::new(1);
        let spawned = std::sync::atomic::AtomicUsize::new(0);
        let next = || Ok(spawned.fetch_add(1, std::sync::atomic::Ordering::SeqCst));

        // Act: borrow and return, borrow again (reused), discard, then borrow (respawned).
        let first = {
            let mut lease = pool.acquire(&next).unwrap();
            *lease.worker_mut()
        };
        let second = {
            let mut lease = pool.acquire(&next).unwrap();
            let id = *lease.worker_mut();
            lease.discard();
            id
        };
        let third = {
            let mut lease = pool.acquire(&next).unwrap();
            *lease.worker_mut()
        };

        // Assert: healthy worker is reused and discarded slot allows a fresh spawn.
        assert_eq!([first, second, third], [0, 0, 1]);
    }

    #[test]
    fn solid_plugin_is_per_file_returns_true() {
        // Arrange: a default SolidPlugin instance.
        let plugin = SolidPlugin { generate: Generate::Dom, hydratable: false };

        // Act: query per-file independence.
        let per_file = plugin.is_per_file();

        // Assert: SolidPlugin declares per-file compilation safety.
        assert!(per_file);
    }
}
