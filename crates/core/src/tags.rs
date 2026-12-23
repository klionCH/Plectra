use std::{
    io::{Read, Seek},
    path::Path,
    time::Duration,
};

use axum::http::HeaderValue;
use lofty::{
    config::ParseOptions,
    file::{AudioFile, FileType, TaggedFile, TaggedFileExt},
    picture::PictureType,
    probe::Probe,
    tag::{Accessor, ItemKey},
};

const AUDIO_EXTENSIONS: [&str; 13] =
    ["mp3", "flac", "wav", "ape", "ogg", "opus", "aac", "m4a", "aiff", "aif", "dsf", "dff", "oga"];

const COVER_NAMES: [&str; 4] = ["cover", "folder", "front", "album"];
const IMAGE_EXTENSIONS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub disc: Option<u32>,
    pub track: Option<u32>,
    pub seconds: Option<u32>,
    pub lyrics: Option<String>,
}

pub fn is_audio_file(path: &str) -> bool {
    extension(path).is_some_and(|found| AUDIO_EXTENSIONS.contains(&found.as_str()))
}

/// Images with other names are often booklets or photos.
pub fn is_cover_image(path: &str) -> bool {
    let name = title_from_path(path).to_lowercase();
    COVER_NAMES.contains(&name.as_str())
        && extension(path).is_some_and(|found| IMAGE_EXTENSIONS.contains(&found.as_str()))
}

pub fn content_type(path: &str) -> HeaderValue {
    HeaderValue::from_static(match extension(path).as_deref() {
        Some("mp3") => "audio/mpeg",
        Some("flac") => "audio/flac",
        Some("wav") => "audio/wav",
        Some("ogg" | "oga" | "opus") => "audio/ogg",
        Some("aac") => "audio/aac",
        Some("m4a") => "audio/mp4",
        Some("aiff" | "aif") => "audio/aiff",
        _ => "application/octet-stream",
    })
}

pub fn title_from_path(path: &str) -> String {
    let name = Path::new(path).file_stem().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// Returns empty tags if the file has none or can't be understood: the song still belongs in the
/// library.
pub fn read_tags<R: Read + Seek>(file: &mut R, path: &str) -> Tags {
    let Some(tagged) = parse(file, path, ParseOptions::new().read_cover_art(false)) else {
        return Tags::default();
    };
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let text = |value: Option<std::borrow::Cow<'_, str>>| {
        value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
    };
    Tags {
        title: text(tag.and_then(|tag| tag.title())),
        artist: text(tag.and_then(|tag| tag.artist())),
        album: text(tag.and_then(|tag| tag.album())),
        album_artist: text(
            tag.and_then(|tag| tag.get_string(ItemKey::AlbumArtist)).map(Into::into),
        ),
        disc: tag.and_then(|tag| tag.disk()),
        track: tag.and_then(|tag| tag.track()),
        seconds: known_seconds(tagged.properties().duration()),
        lyrics: text(tag.and_then(lyrics_of).map(Into::into)),
    }
}

/// MP3 files keep lyrics under a key of their own.
fn lyrics_of(tag: &lofty::tag::Tag) -> Option<&str> {
    tag.get_string(ItemKey::Lyrics).or_else(|| tag.get_string(ItemKey::UnsyncLyrics))
}

/// Returns the front cover, or the first picture if none is marked as such.
pub fn read_cover<R: Read + Seek>(file: &mut R, path: &str) -> Option<Vec<u8>> {
    let options = ParseOptions::new().read_properties(false);
    let tagged = parse(file, path, options)?;
    let pictures = || tagged.tags().iter().flat_map(|tag| tag.pictures());
    let front = pictures().find(|picture| picture.pic_type() == PictureType::CoverFront);
    front.or_else(|| pictures().next()).map(|picture| picture.data().to_vec())
}

fn parse<R: Read + Seek>(file: &mut R, path: &str, options: ParseOptions) -> Option<TaggedFile> {
    let file_type = FileType::from_ext(extension(path)?)?;
    Probe::with_file_type(file, file_type).options(options).read().ok()
}

fn known_seconds(duration: Duration) -> Option<u32> {
    let seconds = duration.as_secs_f64().round() as u32;
    (seconds > 0).then_some(seconds)
}

fn extension(path: &str) -> Option<String> {
    Path::new(path).extension()?.to_str().map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_case_extension_is_audio() {
        assert!(is_audio_file("Musik/Lied.FLAC"));
    }

    #[test]
    fn cover_image_is_not_audio() {
        assert!(!is_audio_file("Musik/cover.jpg"));
    }

    #[test]
    fn folder_image_is_a_cover() {
        assert!(is_cover_image("Musik/Folder.JPG"));
    }

    #[test]
    fn booklet_page_is_not_a_cover() {
        assert!(!is_cover_image("Musik/booklet-03.jpg"));
    }

    #[test]
    fn title_keeps_dots_inside_the_name() {
        assert_eq!(title_from_path("A/01 - Mr. Blue Sky.mp3"), "01 - Mr. Blue Sky");
    }
}
