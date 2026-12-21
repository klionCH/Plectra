//! Reads and writes the M3U format.

use serde::{Deserialize, Serialize};

const HEADER: &str = "#EXTM3U";
const SONG_INFO: &str = "#EXTINF:";
const UNKNOWN_LENGTH: &str = "-1";
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// One song as it stands in the file. It is kept even if the song itself is missing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlaylistEntry {
    pub location: String,
    pub label: Option<String>,
    pub seconds: Option<u32>,
    /// Lines from other programs that belong to this entry. They survive every change.
    pub comments: Vec<String>,
}

pub fn parse(content: &[u8]) -> Vec<PlaylistEntry> {
    let mut entries = Vec::new();
    let mut entry = PlaylistEntry::default();
    for line in decode(content).lines().filter(|line| !line.trim().is_empty()) {
        if let Some(info) = line.strip_prefix(SONG_INFO) {
            (entry.seconds, entry.label) = parse_info(info);
        } else if line.starts_with(HEADER) {
            continue;
        } else if line.starts_with('#') {
            entry.comments.push(line.to_owned());
        } else {
            entry.location = line.to_owned();
            entries.push(std::mem::take(&mut entry));
        }
    }
    entries
}

pub fn write(entries: &[PlaylistEntry]) -> String {
    let mut lines = vec![HEADER.to_owned()];
    for entry in entries {
        lines.extend(entry.comments.iter().map(|comment| on_one_line(comment)));
        if entry.label.is_some() || entry.seconds.is_some() {
            let seconds = entry.seconds.map_or(UNKNOWN_LENGTH.to_owned(), |s| s.to_string());
            let label = on_one_line(entry.label.as_deref().unwrap_or_default());
            lines.push(format!("{SONG_INFO}{seconds},{label}"));
        }
        lines.push(on_one_line(&entry.location));
    }
    lines.join("\n") + "\n"
}

/// Old `.m3u` files are often Latin-1, where every byte is the character with the same number.
fn decode(content: &[u8]) -> String {
    let content = content.strip_prefix(BYTE_ORDER_MARK).unwrap_or(content);
    match std::str::from_utf8(content) {
        Ok(text) => text.to_owned(),
        Err(_) => content.iter().copied().map(char::from).collect(),
    }
}

/// `info` looks like `215,Artist - Title`. Some programs add attributes after the number.
fn parse_info(info: &str) -> (Option<u32>, Option<String>) {
    let (length, label) = info.split_once(',').unwrap_or((info, ""));
    let whole_seconds = length.split([' ', '.']).next().unwrap_or_default();
    let label = label.trim();
    (whole_seconds.parse().ok(), (!label.is_empty()).then(|| label.to_owned()))
}

/// A line break inside a tag would otherwise turn into an entry of its own.
fn on_one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(location: &str) -> PlaylistEntry {
        PlaylistEntry { location: location.into(), ..PlaylistEntry::default() }
    }

    fn locations(content: &[u8]) -> Vec<String> {
        parse(content).into_iter().map(|entry| entry.location).collect()
    }

    #[test]
    fn song_is_written_with_length_and_label() {
        let song = PlaylistEntry {
            label: Some("Käfer - Straße".into()),
            seconds: Some(215),
            ..entry("../Music/Käfer/1.flac")
        };
        assert_eq!(write(&[song]), "#EXTM3U\n#EXTINF:215,Käfer - Straße\n../Music/Käfer/1.flac\n");
    }

    #[test]
    fn unusual_names_survive_writing_and_reading() {
        let songs = [entry("../Music/50% #1 🎵/ä ö.flac"), entry("../Music/a, b - c.mp3")];
        assert_eq!(parse(write(&songs).as_bytes()), songs);
    }

    #[test]
    fn length_and_label_are_read() {
        let song = &parse(b"#EXTM3U\n#EXTINF:215,A - B, C\nx.mp3")[0];
        assert_eq!((song.seconds, song.label.as_deref()), (Some(215), Some("A - B, C")));
    }

    #[test]
    fn unknown_length_is_not_a_length() {
        assert_eq!(parse(b"#EXTINF:-1,A\nx.mp3")[0].seconds, None);
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        assert_eq!(locations(b"\xEF\xBB\xBF#EXTM3U\nx.mp3"), ["x.mp3"]);
    }

    #[test]
    fn windows_line_ends_are_accepted() {
        assert_eq!(locations(b"#EXTM3U\r\nA\\x.mp3\r\n\r\ny.mp3\r\n"), ["A\\x.mp3", "y.mp3"]);
    }

    #[test]
    fn old_encoding_is_understood() {
        assert_eq!(locations(b"K\xE4fer.mp3"), ["Käfer.mp3"]);
    }

    #[test]
    fn lines_from_other_programs_are_kept() {
        let content = "#EXTM3U\n#EXTIMG:a.jpg\nx.mp3\n";
        assert_eq!(write(&parse(content.as_bytes())), content);
    }

    #[test]
    fn line_break_in_a_label_does_not_add_an_entry() {
        let song = PlaylistEntry { label: Some("A\nB".into()), ..entry("x.mp3") };
        assert_eq!(parse(write(&[song]).as_bytes()).len(), 1);
    }

    #[test]
    fn empty_file_has_no_entries() {
        assert!(parse(b"").is_empty());
    }
}
