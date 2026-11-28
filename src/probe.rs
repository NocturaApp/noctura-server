//! Ce codecuri are un film, întrebând `ffprobe` (din FFmpeg), dacă e instalat.
//! Fără el nu verificăm nimic: serverul merge și fără, doar că nu avertizează.
//! `ffprobe` primește calea de pe disc sau o adresă S3 semnată, deci citește doar
//! începutul fișierului, nu tot filmul.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Un fișier stricat sau un S3 care nu răspunde nu țin cererea la nesfârșit.
const WAIT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, Default, Serialize)]
pub struct Codecs {
    /// `h264`, `hevc`, `av1`… sau gol dacă n-are imagine.
    pub video: String,
    pub audio: Vec<String>,
}

#[derive(Deserialize)]
struct Answer {
    streams: Vec<Stream>,
}

#[derive(Deserialize)]
struct Stream {
    codec_type: Option<String>,
    codec_name: Option<String>,
}

/// `None` dacă `ffprobe` lipsește, nu răspunde la timp sau nu înțelege fișierul.
pub async fn probe(source: &str) -> Option<Codecs> {
    let source = source.to_string();
    let output = tokio::task::spawn_blocking(move || run(&source))
        .await
        .ok()??;
    let answer: Answer = serde_json::from_slice(&output).ok()?;
    let mut codecs = Codecs::default();
    for stream in answer.streams {
        let name = stream.codec_name.unwrap_or_default();
        match stream.codec_type.as_deref() {
            Some("video") if codecs.video.is_empty() => codecs.video = name,
            Some("audio") => codecs.audio.push(name),
            _ => {}
        }
    }
    Some(codecs)
}

/// Pornește `ffprobe` și așteaptă cel mult `WAIT`; răspunsul (JSON) e mic.
fn run(source: &str) -> Option<Vec<u8>> {
    let mut child = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type,codec_name",
        ])
        .args(["-of", "json", source])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().ok()? {
            let mut output = Vec::new();
            child.stdout.take()?.read_to_end(&mut output).ok()?;
            return status.success().then_some(output);
        }
        if started.elapsed() > WAIT {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
