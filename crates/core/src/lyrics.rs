//! The only place that knows the LRC format, in which each line of lyrics starts with its time,
//! such as `[01:23.45]`. Lyrics without any time are plain text.

use serde::Serialize;

const SECONDS_PER_MINUTE: f64 = 60.0;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Lyrics {
    None,
    Plain {
        text: String,
    },
    /// Sorted by time. A line without text marks a part without singing.
    Timed {
        lines: Vec<TimedLine>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimedLine {
    pub seconds: f64,
    pub text: String,
}

impl Lyrics {
    /// The start of each timed line. Plain lyrics have none.
    pub fn line_times(&self) -> Vec<f64> {
        match self {
            Self::Timed { lines } => lines.iter().map(|line| line.seconds).collect(),
            _ => Vec::new(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let text = text.trim_start_matches('\u{feff}').trim();
        if text.is_empty() {
            return Self::None;
        }
        let lines = timed_lines(text);
        if lines.is_empty() {
            return Self::Plain { text: text.to_owned() };
        }
        Self::Timed { lines }
    }
}

/// The offset tag moves every line: a positive one shows them earlier.
fn timed_lines(text: &str) -> Vec<TimedLine> {
    let mut offset_seconds = 0.0;
    let mut lines = Vec::new();
    for line in text.lines() {
        let (tags, words) = split_tags(line.trim());
        if let Some(offset) = tags.iter().find_map(|tag| offset_of(tag)) {
            offset_seconds = offset;
        }
        let text = without_word_times(words);
        let times = tags.iter().filter_map(|tag| seconds_of(tag));
        lines.extend(times.map(|seconds| TimedLine { seconds, text: text.clone() }));
    }
    for line in &mut lines {
        line.seconds = (line.seconds - offset_seconds).max(0.0);
    }
    lines.sort_by(|one, other| one.seconds.total_cmp(&other.seconds));
    lines
}

/// `[00:12.00][01:30.00]Chorus` has the tags `00:12.00` and `01:30.00` and the words `Chorus`.
fn split_tags(line: &str) -> (Vec<&str>, &str) {
    let mut tags = Vec::new();
    let mut rest = line;
    while let Some((tag, after)) = rest.strip_prefix('[').and_then(|inner| inner.split_once(']')) {
        tags.push(tag);
        rest = after;
    }
    (tags, rest)
}

/// `mm:ss`, `mm:ss.xx` or `mm:ss:xx`.
fn seconds_of(tag: &str) -> Option<f64> {
    let (minutes, seconds) = tag.split_once(':')?;
    let seconds = seconds.replacen(':', ".", 1);
    let is_number =
        |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !is_number(minutes) || !is_number(&seconds) || minutes.contains('.') {
        return None;
    }
    let seconds: f64 = seconds.parse().ok()?;
    let minutes: f64 = minutes.parse().ok()?;
    (seconds < SECONDS_PER_MINUTE).then_some(minutes * SECONDS_PER_MINUTE + seconds)
}

fn offset_of(tag: &str) -> Option<f64> {
    let milliseconds: f64 = tag.strip_prefix("offset:")?.trim().parse().ok()?;
    Some(milliseconds / MILLISECONDS_PER_SECOND)
}

/// Some files also time each word, as in `<00:12.30>Hello <00:12.80>world`.
fn without_word_times(words: &str) -> String {
    let mut text = String::new();
    let mut rest = words;
    while let Some((before, after)) = rest.split_once('<') {
        text.push_str(before);
        rest = match after.split_once('>') {
            Some((tag, after_tag)) if seconds_of(tag).is_some() => after_tag,
            _ => {
                text.push('<');
                after
            }
        };
    }
    text.push_str(rest);
    text.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(seconds: f64, text: &str) -> TimedLine {
        TimedLine { seconds, text: text.to_owned() }
    }

    fn lines(text: &str) -> Vec<TimedLine> {
        match Lyrics::parse(text) {
            Lyrics::Timed { lines } => lines,
            other => panic!("not timed: {other:?}"),
        }
    }

    #[test]
    fn empty_text_is_no_lyrics() {
        assert_eq!(Lyrics::parse(" \n "), Lyrics::None);
    }

    #[test]
    fn text_without_times_is_plain() {
        let text = "[Chorus]\nÜber den Wolken 🎵";
        assert_eq!(Lyrics::parse(text), Lyrics::Plain { text: text.to_owned() });
    }

    #[test]
    fn line_starts_at_its_time() {
        assert_eq!(lines("[01:02.50]Hello"), [line(62.5, "Hello")]);
    }

    #[test]
    fn time_without_fraction_is_read() {
        assert_eq!(lines("[00:07]Hi"), [line(7.0, "Hi")]);
    }

    #[test]
    fn time_with_colon_before_the_fraction_is_read() {
        assert_eq!(lines("[00:07:25]Hi"), [line(7.25, "Hi")]);
    }

    #[test]
    fn repeated_line_appears_at_each_time() {
        assert_eq!(
            lines("[00:30.00][00:10.00]Chorus"),
            [line(10.0, "Chorus"), line(30.0, "Chorus")]
        );
    }

    #[test]
    fn lines_are_sorted_by_time() {
        assert_eq!(lines("[00:20]B\n[00:10]A"), [line(10.0, "A"), line(20.0, "B")]);
    }

    #[test]
    fn information_tags_are_not_lines() {
        assert_eq!(lines("[ar:Somebody]\n[ti:Song]\n[00:01]A"), [line(1.0, "A")]);
    }

    #[test]
    fn line_without_words_is_kept_as_a_pause() {
        assert_eq!(lines("[00:01]A\n[00:05]"), [line(1.0, "A"), line(5.0, "")]);
    }

    #[test]
    fn positive_offset_shows_lines_earlier() {
        assert_eq!(lines("[offset:+500]\n[00:02]A"), [line(1.5, "A")]);
    }

    #[test]
    fn offset_never_moves_a_line_before_the_start() {
        assert_eq!(lines("[offset:2000]\n[00:01]A"), [line(0.0, "A")]);
    }

    #[test]
    fn word_times_are_removed() {
        assert_eq!(lines("[00:01]<00:01.00>Hello <00:01.50>world"), [line(1.0, "Hello world")]);
    }

    #[test]
    fn angle_brackets_that_are_no_time_stay() {
        assert_eq!(lines("[00:01]a <3 b"), [line(1.0, "a <3 b")]);
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        assert_eq!(lines("\u{feff}[00:01]A"), [line(1.0, "A")]);
    }

    #[test]
    fn umlauts_and_emoji_survive() {
        assert_eq!(lines("[00:01]Grüße 🎵 #1 100%"), [line(1.0, "Grüße 🎵 #1 100%")]);
    }

    #[test]
    fn windows_line_endings_are_read() {
        assert_eq!(lines("[00:01]A\r\n[00:02]B"), [line(1.0, "A"), line(2.0, "B")]);
    }
}
