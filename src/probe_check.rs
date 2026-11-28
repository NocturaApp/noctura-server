//! Ce nu poate reda un browser, după codecuri și după felul fișierului. Răspunsul
//! sunt cuvinte scurte, traduse în pagină (`web/words.js`); VLC le redă pe toate.

use crate::probe::Codecs;

/// Imaginea pe care o redă orice browser de azi.
const VIDEO_OK: [&str; 4] = ["h264", "vp8", "vp9", "av1"];
/// Sunetul pe care îl redă orice browser de azi (AC3, DTS, TrueHD nu).
const AUDIO_OK: [&str; 5] = ["aac", "mp3", "opus", "vorbis", "flac"];
/// Fișierele pe care le deschid toate browserele, și Safari pe iPhone.
const BOX_OK: [&str; 4] = ["mp4", "m4v", "webm", "mov"];

pub fn problems(codecs: &Codecs, path: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if !codecs.video.is_empty() && !VIDEO_OK.contains(&codecs.video.as_str()) {
        found.push("codec-video");
    }
    // Ajunge o pistă de sunet bună: browserul o alege pe ea.
    let mut audio_ok = codecs.audio.is_empty();
    for audio in &codecs.audio {
        if AUDIO_OK.contains(&audio.as_str()) {
            audio_ok = true;
        }
    }
    if !audio_ok {
        found.push("codec-audio");
    }
    let extension = path.rsplit('.').next().unwrap_or("").to_lowercase();
    if !BOX_OK.contains(&extension.as_str()) {
        found.push("container");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::problems;
    use crate::probe::Codecs;

    fn codecs(video: &str, audio: &[&str]) -> Codecs {
        let audio = audio.iter().map(|name| name.to_string()).collect();
        Codecs {
            video: video.to_string(),
            audio,
        }
    }

    #[test]
    fn browsers_play_h264_with_aac_in_mp4() {
        assert!(problems(&codecs("h264", &["aac"]), "Film.mp4").is_empty());
        assert!(problems(&codecs("h264", &["ac3", "aac"]), "a/Film.MP4").is_empty());
        let hevc = problems(&codecs("hevc", &["ac3"]), "Film.mkv");
        assert_eq!(hevc, ["codec-video", "codec-audio", "container"]);
    }
}
