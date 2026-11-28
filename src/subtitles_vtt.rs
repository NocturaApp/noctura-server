//! Subtitrările ajung la browser și la Stremio ca WebVTT, singurul format pe care
//! `<track>` îl înțelege. Un SRT diferă doar prin antet și prin virgula din timp
//! (`00:01:02,500`). Multe SRT-uri românești vechi sunt în Windows-1250, nu UTF-8:
//! fără conversie, „ș” și „ț” ar ieși semne de întrebare.

use encoding_rs::WINDOWS_1250;

pub fn to_vtt(bytes: &[u8]) -> String {
    let text = text_of(bytes);
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    if text.starts_with("WEBVTT") {
        return text;
    }
    let mut vtt = String::from("WEBVTT\n\n");
    for line in text.lines() {
        match line.contains("-->") {
            true => vtt.push_str(&line.replace(',', ".")),
            false => vtt.push_str(line),
        }
        vtt.push('\n');
    }
    vtt
}

fn text_of(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => WINDOWS_1250.decode(bytes).0.into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::to_vtt;

    #[test]
    fn srt_becomes_vtt_and_old_romanian_text_is_read() {
        let srt = b"1\r\n00:00:01,000 --> 00:00:02,500\r\nBun\xe3 ziua, \xaatefan\r\n";
        let vtt = to_vtt(srt);
        assert!(vtt.starts_with("WEBVTT\n\n1\n00:00:01.000 --> 00:00:02.500\n"));
        assert!(vtt.contains("Bună ziua, Ştefan"));
        assert_eq!(to_vtt(b"WEBVTT\n\nx"), "WEBVTT\n\nx");
    }
}
