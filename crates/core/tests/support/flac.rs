const SAMPLE_RATE: u64 = 44_100;
const STREAM_INFO: u8 = 0;
const VORBIS_COMMENT: u8 = 4;
const PICTURE: u8 = 6;
const LAST_BLOCK: u8 = 0x80;

/// A FLAC file with real headers and tags but no sound.
pub fn flac(tags: &[(&str, &str)], seconds: u64) -> Vec<u8> {
    with_blocks(seconds, &[(VORBIS_COMMENT, vorbis_comment(tags))])
}

pub fn flac_with_cover(image: &[u8]) -> Vec<u8> {
    with_blocks(60, &[(VORBIS_COMMENT, vorbis_comment(&[])), (PICTURE, picture(image))])
}

fn with_blocks(seconds: u64, blocks: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut file = b"fLaC".to_vec();
    file.extend(block(STREAM_INFO, &stream_info(seconds)));
    for (index, (kind, content)) in blocks.iter().enumerate() {
        let last = if index + 1 == blocks.len() { LAST_BLOCK } else { 0 };
        file.extend(block(kind | last, content));
    }
    file.extend([0; 64]);
    file
}

fn block(kind: u8, content: &[u8]) -> Vec<u8> {
    let length = (content.len() as u32).to_be_bytes();
    [&[kind], &length[1..], content].concat()
}

fn stream_info(seconds: u64) -> Vec<u8> {
    let block_sizes = [0x10, 0, 0x10, 0];
    let frame_sizes = [0; 6];
    let stereo = 1 << 41;
    let sixteen_bit = 15 << 36;
    let format = (SAMPLE_RATE << 44) | stereo | sixteen_bit | (seconds * SAMPLE_RATE);
    let checksum = [0; 16];
    [&block_sizes[..], &frame_sizes, &format.to_be_bytes(), &checksum].concat()
}

fn picture(image: &[u8]) -> Vec<u8> {
    let front_cover = 3u32.to_be_bytes();
    let media_type = b"image/png";
    let media_type_length = (media_type.len() as u32).to_be_bytes();
    let no_description_and_unknown_size = [0; 20];
    let length = (image.len() as u32).to_be_bytes();
    [
        &front_cover[..],
        &media_type_length,
        media_type,
        &no_description_and_unknown_size,
        &length,
        image,
    ]
    .concat()
}

fn vorbis_comment(tags: &[(&str, &str)]) -> Vec<u8> {
    let mut comment = text("test");
    comment.extend((tags.len() as u32).to_le_bytes());
    for (name, value) in tags {
        comment.extend(text(&format!("{name}={value}")));
    }
    comment
}

fn text(value: &str) -> Vec<u8> {
    [&(value.len() as u32).to_le_bytes(), value.as_bytes()].concat()
}
