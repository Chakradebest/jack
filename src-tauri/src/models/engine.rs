//! Runs the AI on this computer, with llama.cpp's own server as a hidden helper program.
//!
//! It exists only while Jack needs it. Ending it is what frees the graphics card, so
//! nothing of Jack's can stay behind there.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

use super::ai::Service;
use super::text;
use crate::platform;

/// How much the model can keep in mind.
const CONTEXT: &str = "16384";
/// If Jack forgets to stop the engine, it stops by itself after this long without work.
const FORGOTTEN: Duration = Duration::from_secs(180);
const SERVER: &str = if cfg!(windows) {
    "llama-server.exe"
} else {
    "llama-server"
};

/// Where downloaded models are kept, decided once when Jack starts.
pub static DOWNLOADS: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Where the installer put what comes with Jack. On Mac and Linux that isn't beside the program.
pub static PACKED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// `models/<kind>`: beside the program, in a folder above it, or among the downloads.
pub fn folder(kind: &str) -> Option<PathBuf> {
    let downloaded = DOWNLOADS.get().map(|d| d.join(kind));
    // A test can ask for downloads only, to see what a new person sees.
    if cfg!(debug_assertions) && kind != "engine" && std::env::var_os("JACK_TEST_NEW").is_some() {
        return downloaded.filter(|p| p.is_dir());
    }
    let program = std::env::current_exe().ok()?;
    let beside = program.ancestors().map(|a| a.join("models").join(kind));
    let packed = PACKED.get().map(|d| d.join("models").join(kind));
    beside.chain(packed).chain(downloaded).find(|p| p.is_dir())
}

#[derive(Debug, Clone, Serialize)]
pub struct Model {
    pub name: String,
    pub size: u64,
}

/// Every folder in `models/ai` that holds a `model.gguf`.
pub fn installed() -> Vec<Model> {
    let Some(Ok(folders)) = folder("ai").map(std::fs::read_dir) else {
        return vec![];
    };
    let mut all: Vec<Model> = folders
        .flatten()
        .filter_map(|f| {
            let size = |name| std::fs::metadata(f.path().join(name)).map(|m| m.len());
            let size = size("model.gguf").ok()? + size("eyes.gguf").unwrap_or(0);
            Some(Model {
                name: f.file_name().to_string_lossy().into_owned(),
                size,
            })
        })
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// Why the AI can't run on this computer, or `None` if all its files are here.
pub fn missing() -> Option<&'static str> {
    if program().is_none() {
        Some("The AI engine is missing. Please install Jack again.")
    } else if installed().is_empty() {
        Some("Jack’s AI isn’t on this computer yet.")
    } else {
        None
    }
}

fn program() -> Option<PathBuf> {
    let versions = std::fs::read_dir(folder("engine")?).ok()?;
    let inside = versions.flatten().flat_map(|v| {
        // Some downloads have one more folder inside.
        let deeper = std::fs::read_dir(v.path())
            .into_iter()
            .flatten()
            .flatten()
            .map(|d| d.path());
        std::iter::once(v.path()).chain(deeper).collect::<Vec<_>>()
    });
    inside.map(|f| f.join(SERVER)).find(|p| p.is_file())
}

struct Running {
    child: Child,
    model: String,
    service: Service,
}

#[derive(Default)]
pub struct Engine {
    running: Mutex<Option<Running>>,
    ready: AtomicBool,
    working: AtomicUsize,
    used: std::sync::Mutex<Option<Instant>>,
    watched: AtomicBool,
    /// The graphics card to use. Finding out takes a moment, so it's asked only once.
    card: tokio::sync::OnceCell<Option<String>>,
}

/// While this exists, the engine isn't stopped.
pub struct InUse(Arc<Engine>);

impl Drop for InUse {
    fn drop(&mut self) {
        self.0.working.fetch_sub(1, Ordering::SeqCst);
        *self.0.used.lock().unwrap() = Some(Instant::now());
    }
}

impl Engine {
    pub fn is_ready(&self) -> bool {
        self.ready.load(Ordering::SeqCst)
    }

    /// Starts the engine if needed, and says where to reach it.
    pub async fn get(self: &Arc<Self>, wanted: &str) -> Result<(Service, InUse), String> {
        self.working.fetch_add(1, Ordering::SeqCst);
        let in_use = InUse(self.clone());
        let mut running = self.running.lock().await;
        if let Some(r) = running.as_mut() {
            if r.model == wanted && r.child.try_wait().is_ok_and(|ended| ended.is_none()) {
                return Ok((r.service.clone(), in_use));
            }
        }
        self.ready.store(false, Ordering::SeqCst);
        *running = None; // ends the old one first, so two never share the card
        let started = self.start(wanted).await?;
        let service = started.service.clone();
        *running = Some(started);
        self.ready.store(true, Ordering::SeqCst);
        drop(running);
        self.watch();
        Ok((service, in_use))
    }

    async fn start(&self, wanted: &str) -> Result<Running, String> {
        if let Some(problem) = missing() {
            return Err(problem.into());
        }
        let (Some(program), Some(models)) = (program(), folder("ai")) else {
            return Err("The AI engine is missing.".into());
        };
        // An unknown name, such as one from an older Jack, means the first model there is.
        let all = installed();
        let model = all.iter().find(|m| m.name == wanted).unwrap_or(&all[0]);
        let files = models.join(&model.name);
        let card = self.card.get_or_init(|| best_card(&program)).await;
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map_err(text)?
            .port();
        let key = random_key();

        // Few processor threads, so other apps stay smooth. Without a graphics card the
        // processor does all the work, so it gets half of it.
        let half = std::thread::available_parallelism().map_or(4, |n| n.get() / 2);
        let threads = if card.is_some() { 4 } else { half.max(4) };
        let mut command = hidden(&program);
        command.arg("--model").arg(files.join("model.gguf"));
        if files.join("eyes.gguf").is_file() {
            command.arg("--mmproj").arg(files.join("eyes.gguf"));
        }
        command.args([
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--ctx-size",
            CONTEXT,
        ]);
        // One question at a time. The
        // engine itself moves part of the model off the card when other apps have filled it.
        command.args([
            "--parallel",
            "1",
            "--threads",
            &threads.to_string(),
            "--cache-ram",
            "0",
            "--fit",
            "on",
        ]);
        // Copies of its memory, for going back in long chats. Jack never does, and now and then
        // the engine froze right after making one.
        command.args(["--ctx-checkpoints", "0"]);
        // Much quicker to start than the normal way of reading the file.
        command.args(["--load-mode", "dio", "--no-warmup", "--no-webui"]);
        if let Some(card) = card {
            command.args(["--device", card]);
        }
        // Repeating recorded work is a little quicker, but RTX 50 laptop cards now and then hang
        // on it for many seconds (nvlddmkm 153 in Windows' log, llama.cpp issue 27330).
        command.env("GGML_VK_DISABLE_GRAPH_REPLAY", "1");
        // Without the key, no other program or web page can use Jack's AI.
        command.env("LLAMA_API_KEY", &key);
        #[cfg(debug_assertions)]
        if let Some(log) = std::env::var_os("JACK_ENGINE_LOG") {
            // A new name for each start, so a restart does not erase what went wrong.
            let mut log = log;
            log.push(format!(".{port}.txt"));
            command.arg("--log-file").arg(log);
        }
        let mut child = command
            .spawn()
            .map_err(|e| format!("The AI engine didn't start: {e}"))?;
        platform::end_with_jack(&child);

        let service = Service::here(format!("http://127.0.0.1:{port}"), key, card.is_some());
        let began = Instant::now();
        while !service.is_up().await {
            if child.try_wait().map_err(text)?.is_some() {
                return Err("The AI couldn't start. Your graphics card may be full: close a heavy app and try again.".into());
            }
            if began.elapsed() > Duration::from_secs(120) {
                return Err("The AI took too long to start.".into());
            }
            tokio::time::sleep(Duration::from_millis(60)).await;
        }
        Ok(Running {
            child,
            model: wanted.into(),
            service,
        })
    }

    /// Ends the engine, unless it's answering something right now.
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        if self.working.load(Ordering::SeqCst) > 0 {
            return;
        }
        self.ready.store(false, Ordering::SeqCst);
        if let Some(mut old) = running.take() {
            let _ = old.child.kill().await; // waits until it is really gone
        }
    }

    /// Ends an engine that got stuck, even if something is still waiting for it.
    pub async fn give_up(&self) {
        let mut running = self.running.lock().await;
        self.ready.store(false, Ordering::SeqCst);
        if let Some(mut old) = running.take() {
            let _ = old.child.kill().await;
        }
    }

    fn watch(self: &Arc<Self>) {
        if self.watched.swap(true, Ordering::SeqCst) {
            return;
        }
        let engine = Arc::downgrade(self);
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let Some(engine) = engine.upgrade() else {
                    return;
                };
                let idle = engine
                    .used
                    .lock()
                    .unwrap()
                    .is_some_and(|t| t.elapsed() > FORGOTTEN);
                if idle && engine.is_ready() {
                    engine.stop().await;
                }
            }
        });
    }
}

fn hidden(program: &PathBuf) -> Command {
    let mut command = Command::new(program);
    let nothing = std::process::Stdio::null;
    command
        .stdin(nothing())
        .stdout(nothing())
        .stderr(nothing())
        .kill_on_drop(true);
    platform::in_background(&mut command);
    command
}

async fn best_card(program: &PathBuf) -> Option<String> {
    let mut command = hidden(program);
    command
        .arg("--list-devices")
        .stdout(std::process::Stdio::piped());
    let output = tokio::time::timeout(Duration::from_secs(20), command.output())
        .await
        .ok()?
        .ok()?;
    choose_card(&String::from_utf8_lossy(&output.stdout))
}

/// A real graphics card beats the one built into the processor, even though the built-in one
/// claims more memory, because that is just the computer's ordinary memory.
fn choose_card(list: &str) -> Option<String> {
    let cards = list.lines().filter_map(|line| {
        let (id, rest) = line.trim().split_once(": ")?;
        let (name, memory) = rest.rsplit_once(" (")?;
        let memory: u32 = memory.split(' ').next()?.parse().ok()?;
        let name = name.to_lowercase();
        let real = [
            "nvidia",
            "geforce",
            "radeon rx",
            "radeon pro",
            "arc(tm) a",
            "arc(tm) b",
        ];
        Some((
            real.iter().any(|r| name.contains(r)),
            memory,
            id.to_string(),
        ))
    });
    cards.max().map(|(_, _, id)| id)
}

fn random_key() -> String {
    use std::hash::{BuildHasher, Hasher, RandomState};
    // Each RandomState starts from random numbers given by the system.
    (0..4)
        .map(|_| format!("{:016x}", RandomState::new().build_hasher().finish()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_graphics_card_is_chosen() {
        let list = "Available devices:\n  Vulkan0: Intel(R) Graphics (18313 MiB, 17545 MiB free)\n  Vulkan1: NVIDIA GeForce RTX 5080 Laptop GPU (16003 MiB, 15235 MiB free)\n";
        assert_eq!(choose_card(list).as_deref(), Some("Vulkan1"));
        assert_eq!(
            choose_card("Available devices:\n  MTL0: Apple M4 (12000 MiB, 11000 MiB free)")
                .as_deref(),
            Some("MTL0")
        );
        assert_eq!(choose_card("Available devices:\n"), None);
    }

    #[test]
    fn keys_are_long_and_never_the_same() {
        assert_eq!(random_key().len(), 64);
        assert_ne!(random_key(), random_key());
    }
}
