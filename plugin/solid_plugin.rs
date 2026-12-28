use anyhow::{Context, Result, anyhow, bail};
use rules_rolldown::plugin::{LibraryPlugin, Module, Registry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// Registers the `solid` library plugin with the `rules-rolldown` runner.
pub fn register(registry: &mut Registry) {
    registry.library::<SolidPlugin>("solid");
}

/// Deserialized plugin configuration passed from `solid_plugin()` in `defs.bzl`.
#[derive(Deserialize)]
struct SolidPlugin {
    compiler: String,
    wasm: String,
    #[serde(default = "default_node")]
    node: String,
    #[serde(default = "default_generate")]
    generate: String,
    #[serde(default)]
    hydratable: bool,
}

fn default_node() -> String {
    "node".to_string()
}

fn default_generate() -> String {
    "dom".to_string()
}

/// NDJSON request payload written to the persistent Node compiler worker.
#[derive(Serialize)]
struct Request<'a> {
    path: &'a str,
    code: &'a str,
    generate: &'a str,
    hydratable: bool,
}

/// NDJSON response payload read back from the persistent Node compiler worker.
#[derive(Deserialize)]
struct Response {
    code: Option<String>,
    error: Option<String>,
}

/// Long-lived Node subprocess running the bundled Solid v2 WASI compiler over stdin/stdout.
struct Worker {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Worker {
    /// Spawns a Node worker with `SOLID_COMPILER_WASM` pointing to the staged WASI binary.
    fn spawn(node: &str, compiler: &str, wasm: &str) -> Result<Self> {
        let mut child = Command::new(node)
            // Suppress Node's ExperimentalWarning for WASI so stderr stays clean.
            .arg("--no-warnings")
            .arg(compiler)
            .env("SOLID_COMPILER_WASM", wasm)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| format!("starting SolidJS compiler `{node} {compiler}`"))?;
        let stdin = child.stdin.take().ok_or_else(|| anyhow!("missing worker stdin"))?;
        let stdout = BufReader::new(child.stdout.take().ok_or_else(|| anyhow!("missing worker stdout"))?);
        Ok(Self { _child: child, stdin, stdout })
    }

    /// Sends one module over NDJSON and returns the compiled JSX output.
    fn transform(&mut self, request: &Request<'_>) -> Result<String> {
        serde_json::to_writer(&mut self.stdin, request)?;
        self.stdin.write_all(b"\n")?;
        self.stdin.flush()?;
        let mut line = String::new();
        let read = self.stdout.read_line(&mut line)?;
        if read == 0 {
            bail!("SolidJS compiler worker exited unexpectedly while compiling {}", request.path);
        }
        let response: Response = serde_json::from_str(&line)
            .with_context(|| format!("invalid response from SolidJS compiler for {}", request.path))?;
        if let Some(error) = response.error {
            bail!("SolidJS JSX transform failed for {}: {error}", request.path);
        }
        response.code.ok_or_else(|| anyhow!("missing transformed code for {}", request.path))
    }
}

/// Process-wide pool of warm Node workers keyed by `(node, compiler, wasm)` paths so WASI
/// startup is paid once per CLI invocation.
fn workers() -> &'static Mutex<BTreeMap<(String, String, String), Worker>> {
    static WORKERS: OnceLock<Mutex<BTreeMap<(String, String, String), Worker>>> = OnceLock::new();
    WORKERS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

impl LibraryPlugin for SolidPlugin {
    fn files(&self) -> Vec<String> {
        // Only intercept JSX/TSX modules; plain `.ts`/`.js` files bypass the Node worker.
        vec!["**/*.tsx".into(), "**/*.jsx".into()]
    }

    fn transform(&self, module: &mut Module) -> Result<()> {
        let key = (self.node.clone(), self.compiler.clone(), self.wasm.clone());
        let request = Request {
            path: &module.path,
            code: &module.code,
            generate: &self.generate,
            hydratable: self.hydratable,
        };
        let mut pool = workers().lock().map_err(|_| anyhow!("SolidJS worker mutex poisoned"))?;
        if !pool.contains_key(&key) {
            pool.insert(key.clone(), Worker::spawn(&self.node, &self.compiler, &self.wasm)?);
        }
        let result = pool.get_mut(&key).unwrap().transform(&request);
        match result {
            Ok(code) => {
                module.code = code;
                Ok(())
            }
            Err(first_err) => {
                // If a pooled worker died mid-build, respawn once before surfacing the error.
                pool.remove(&key);
                let mut fresh = Worker::spawn(&self.node, &self.compiler, &self.wasm)?;
                let code = fresh.transform(&request).map_err(|_| first_err)?;
                pool.insert(key, fresh);
                module.code = code;
                Ok(())
            }
        }
    }
}
