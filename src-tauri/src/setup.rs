//! Fetches Jack's AI and voice the first time it opens, so the installer can stay small.
//!
//! Every file is one exact version with a known fingerprint. A damaged or changed file is
//! thrown away. A download that was interrupted carries on where it stopped.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

struct Item {
    what: &'static str,
    from: &'static str,
    size: u64,
    sha256: &'static str,
    /// Inside the `models` folder. An archive ends in .tar.bz2 and is unpacked beside itself.
    to: &'static str,
}

const FULL: [Item; 2] = [
    Item {
        what: "Jack’s AI",
        from: "https://huggingface.co/lmstudio-community/Qwen3.5-9B-GGUF/resolve/1379f25c6b505a3fc737bd7818cb09389cf807c1/mmproj-Qwen3.5-9B-BF16.gguf",
        size: 921_704_480,
        sha256: "330d17547bfdbcd0e7a0cb3f4b06b4ceeac0aaa1e449122d9d66ef957aeb74b3",
        to: "ai/qwen3.5-9b/eyes.gguf",
    },
    Item {
        what: "Jack’s AI",
        from: "https://huggingface.co/lmstudio-community/Qwen3.5-9B-GGUF/resolve/1379f25c6b505a3fc737bd7818cb09389cf807c1/Qwen3.5-9B-Q4_K_M.gguf",
        size: 5_627_044_256,
        sha256: "cd76ec205963b3b33350093e6904d9de16c4e666fd104e1f632d25c7f15f2a13",
        to: "ai/qwen3.5-9b/model.gguf",
    },
];
const LIGHT: [Item; 2] = [
    Item {
        what: "Jack’s AI",
        from: "https://huggingface.co/lmstudio-community/Qwen3.5-4B-GGUF/resolve/f9f88ac3e234be915e23811a6d28ea287bdb927e/mmproj-Qwen3.5-4B-BF16.gguf",
        size: 675_568_768,
        sha256: "ae08d9d7eceb8f2d0672d61b5e6aa78b611f2942b55ed71d21414980cc454b91",
        to: "ai/qwen3.5-4b/eyes.gguf",
    },
    Item {
        what: "Jack’s AI",
        from: "https://huggingface.co/lmstudio-community/Qwen3.5-4B-GGUF/resolve/f9f88ac3e234be915e23811a6d28ea287bdb927e/Qwen3.5-4B-Q4_K_M.gguf",
        size: 2_707_513_696,
        sha256: "25082a7dd3776cc3c741c6347d3bd04523f05796607b3fbc32fa3a25dfa1418c",
        to: "ai/qwen3.5-4b/model.gguf",
    },
];
const VOICE: [Item; 4] = [
    Item {
        what: "hearing “Hey Jack”",
        from: "https://github.com/k2-fsa/sherpa-onnx/releases/download/kws-models/sherpa-onnx-kws-zipformer-gigaspeech-3.3M-2024-01-01.tar.bz2",
        size: 17_626_723,
        sha256: "f170013b4716e41b62b9bfd809687c207cef798ef9bc6534d524e17af9b6561a",
        to: "voice/sherpa-onnx-kws-zipformer-gigaspeech-3.3M-2024-01-01.tar.bz2",
    },
    Item {
        what: "noticing speech",
        from: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx",
        size: 643_854,
        sha256: "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6",
        to: "voice/silero_vad.onnx",
    },
    Item {
        what: "Jack’s voice",
        from: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2",
        size: 349_886_476,
        sha256: "60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4",
        to: "voice/kokoro-multi-lang-v1_0.tar.bz2",
    },
    Item {
        what: "understanding speech",
        from: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2",
        size: 488_251_891,
        sha256: "a2bc508667e1016024d4a335627c1f3d866a0b9e70a2279fed299b18e756e3d1",
        to: "voice/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2",
    },
];

/// The model each choice brings, as it is called in Settings.
pub fn model_of(edition: &str) -> Option<&'static str> {
    match edition {
        "full" => Some("qwen3.5-9b"),
        "light" => Some("qwen3.5-4b"),
        _ => None,
    }
}

fn items(edition: &str) -> impl Iterator<Item = &'static Item> {
    let ai = if edition == "light" { &LIGHT } else { &FULL };
    ai.iter().chain(&VOICE)
}

impl Item {
    /// What exists once this item is completely here.
    fn result(&self, models: &Path) -> PathBuf {
        models.join(self.to.trim_end_matches(".tar.bz2"))
    }

    fn part(&self, models: &Path) -> PathBuf {
        models.join(format!("{}.part", self.to))
    }
}

#[derive(Clone, Serialize)]
pub struct Progress {
    what: &'static str,
    done: u64,
    total: u64,
}

#[derive(Default)]
pub struct Setup {
    pub running: AtomicBool,
    pub cancel: AtomicBool,
}

/// Downloads whatever is still missing for this choice into `models`.
pub async fn run(
    app: &AppHandle,
    setup: &Setup,
    models: &Path,
    edition: &str,
) -> Result<(), String> {
    let missing: Vec<&Item> = items(edition)
        .filter(|i| !i.result(models).exists())
        .collect();
    let total = missing.iter().map(|i| i.size).sum();
    let mut before = 0;
    for item in missing {
        let tell = |done: u64| {
            let _ = app.emit(
                "setup",
                Progress {
                    what: item.what,
                    done: before + done,
                    total,
                },
            );
        };
        fetch(item, models, &setup.cancel, tell).await?;
        before += item.size;
    }
    Ok(())
}

async fn fetch(
    item: &Item,
    models: &Path,
    cancel: &AtomicBool,
    tell: impl Fn(u64),
) -> Result<(), String> {
    let part = item.part(models);
    let disk = |e: std::io::Error| format!("Jack couldn't save the file: {e}. Is the disk full?");
    std::fs::create_dir_all(part.parent().unwrap_or(models)).map_err(disk)?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .user_agent("jack-setup")
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())?;

    // A shaky connection is normal for big files, so try again a few times before giving up.
    let mut tries = 0;
    loop {
        let have = std::fs::metadata(&part).map_or(0, |m| m.len());
        if have >= item.size {
            break;
        }
        match continue_from(&client, item, &part, have, cancel, &tell).await {
            Ok(()) => {}
            Err(Stopped::Cancelled) => {
                return Err("Stopped. It carries on from here next time.".into())
            }
            Err(Stopped::Disk(e)) => return Err(disk(e)),
            Err(Stopped::Connection) => {
                // Any progress at all means the connection still works.
                let more = std::fs::metadata(&part).map_or(0, |m| m.len());
                tries = if more > have { 0 } else { tries + 1 };
                if tries > 4 {
                    return Err("The download keeps stopping. Check your internet, then try again. It carries on from here.".into());
                }
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }

    let (check, wanted) = (part.clone(), item.sha256);
    let whole = tauri::async_runtime::spawn_blocking(move || fingerprint(&check)).await;
    if !whole.is_ok_and(|f| f.is_ok_and(|f| f == wanted)) {
        let _ = std::fs::remove_file(&part);
        return Err("A file arrived damaged, so it was removed. Please try again.".into());
    }
    let result = item.result(models);
    if !item.to.ends_with(".tar.bz2") {
        return std::fs::rename(&part, &result).map_err(disk);
    }
    // Unpack somewhere else first, so a half unpacked folder never looks finished.
    let half = models.join("voice/unpacking");
    let _ = std::fs::remove_dir_all(&half);
    std::fs::create_dir_all(&half).map_err(disk)?;
    let mut command = tokio::process::Command::new(tar());
    crate::platform::in_background(&mut command);
    let done = command
        .arg("-xf")
        .arg(&part)
        .arg("-C")
        .arg(&half)
        .status()
        .await;
    let name = result.file_name().unwrap_or_default();
    if !done.is_ok_and(|s| s.success()) || std::fs::rename(half.join(name), &result).is_err() {
        return Err("Jack couldn't unpack its voice. Is the disk full?".into());
    }
    let _ = std::fs::remove_dir_all(&half);
    let _ = std::fs::remove_file(&part);
    Ok(())
}

/// Windows has its own tar since Windows 10. Other programs' versions can't always read these.
fn tar() -> PathBuf {
    let windows = std::env::var_os("SystemRoot").map(|r| Path::new(&r).join("System32/tar.exe"));
    windows
        .filter(|t| t.is_file())
        .unwrap_or_else(|| "tar".into())
}

enum Stopped {
    Cancelled,
    Connection,
    Disk(std::io::Error),
}

async fn continue_from(
    client: &reqwest::Client,
    item: &Item,
    part: &Path,
    have: u64,
    cancel: &AtomicBool,
    tell: &impl Fn(u64),
) -> Result<(), Stopped> {
    let mut request = client.get(item.from);
    if have > 0 {
        request = request.header("Range", format!("bytes={have}-"));
    }
    let reply = request
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| Stopped::Connection)?;
    // 206 means the server continues; anything else starts from the beginning again.
    let continues = reply.status().as_u16() == 206;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(continues)
        .truncate(!continues)
        .open(part)
        .map_err(Stopped::Disk)?;
    let mut done = if continues { have } else { 0 };
    let mut told = Instant::now();
    let mut stream = reply.bytes_stream();
    while let Some(bytes) = stream.next().await {
        if cancel.load(Ordering::SeqCst) {
            return Err(Stopped::Cancelled);
        }
        let bytes = bytes.map_err(|_| Stopped::Connection)?;
        file.write_all(&bytes).map_err(Stopped::Disk)?;
        done += bytes.len() as u64;
        if told.elapsed() > Duration::from_millis(200) {
            told = Instant::now();
            tell(done);
        }
    }
    if done < item.size {
        Err(Stopped::Connection)
    } else {
        Ok(())
    }
}

fn fingerprint(file: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(file)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        hash.update(&buffer[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_exact_and_safe() {
        for item in items("full").chain(items("light")) {
            assert!(item.from.starts_with("https://"), "{}", item.from);
            assert_eq!(item.sha256.len(), 64);
            assert!(!item.to.contains("..") && !Path::new(item.to).is_absolute());
        }
        for edition in ["full", "light"] {
            let folder = format!("ai/{}/model.gguf", model_of(edition).unwrap());
            assert!(items(edition).any(|i| i.to == folder));
        }
    }

    /// Uses the internet, 18 MB. Run with: cargo test really_fetches -- --ignored
    #[test]
    #[ignore]
    fn really_fetches_and_continues() {
        let models = std::env::temp_dir().join(format!("jack-setup-{}", std::process::id()));
        let item = &VOICE[0];
        // Pretend an earlier download stopped early.
        std::fs::create_dir_all(models.join("voice")).unwrap();
        let wait = tauri::async_runtime::block_on::<_>;
        let start = wait(async {
            let reply = reqwest::Client::new()
                .get(item.from)
                .header("Range", "bytes=0-999999")
                .send()
                .await
                .unwrap();
            reply.bytes().await.unwrap()
        });
        assert_eq!(start.len(), 1_000_000);
        std::fs::write(item.part(&models), start).unwrap();
        let first = std::sync::atomic::AtomicU64::new(0);
        let _ =
            tauri::async_runtime::block_on(fetch(item, &models, &AtomicBool::new(false), |done| {
                let _ = first.compare_exchange(0, done, Ordering::SeqCst, Ordering::SeqCst);
            }))
            .unwrap();
        assert!(
            first.load(Ordering::SeqCst) > 1_000_000,
            "it started from the beginning"
        );
        assert!(item.result(&models).join("tokens.txt").is_file());
        assert!(!item.part(&models).exists());
        // A damaged file must never be used.
        std::fs::write(item.part(&models), vec![7; item.size as usize]).unwrap();
        std::fs::remove_dir_all(item.result(&models)).unwrap();
        assert!(tauri::async_runtime::block_on(fetch(
            item,
            &models,
            &AtomicBool::new(false),
            |_| ()
        ))
        .is_err());
        assert!(!item.result(&models).exists() && !item.part(&models).exists());
        std::fs::remove_dir_all(&models).unwrap();
    }
}
