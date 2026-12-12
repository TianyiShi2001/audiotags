use audiotags::{MimeType, Picture, Tag};
use id3::Timestamp;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::str::FromStr;
use tempfile::Builder;

macro_rules! test_file {
    ( $function:ident, $file:expr ) => {
        #[test]
        fn $function() {
            let path = Path::new($file);
            let mut suffix = OsString::from(".");
            suffix.push(path.extension().unwrap());
            let tmp = Builder::new().suffix(&suffix).tempfile().unwrap();
            fs::copy($file, &tmp).unwrap();
            let tmp_path = tmp.path();

            let mut tags = Tag::default().read_from_path(tmp_path).unwrap();
            tags.set_title("foo title");
            assert_eq!(tags.title(), Some("foo title"));
            tags.remove_title();
            assert!(tags.title().is_none());
            tags.remove_title(); // should not panic

            tags.set_artist("foo artist");
            assert_eq!(tags.artist(), Some("foo artist"));
            tags.remove_artist();
            assert!(tags.artist().is_none());
            tags.remove_artist();

            tags.set_date(Timestamp::from_str("2020-05-22").unwrap());
            assert_eq!(
                tags.date(),
                Some(Timestamp::from_str("2020-05-22").unwrap())
            );
            tags.remove_date();
            assert!(tags.date().is_none());
            tags.remove_date();

            tags.set_year(2020);
            assert_eq!(tags.year(), Some(2020));
            tags.remove_year();
            assert!(tags.year().is_none());
            tags.remove_year();

            tags.set_album_title("foo album title");
            assert_eq!(tags.album_title(), Some("foo album title"));
            tags.remove_album_title();
            assert!(tags.album_title().is_none());
            tags.remove_album_title();

            tags.set_album_artist("foo album artist");
            assert_eq!(tags.album_artist(), Some("foo album artist"));
            tags.remove_album_artist();
            assert!(tags.album_artist().is_none());
            tags.remove_album_artist();

            let cover = Picture {
                mime_type: MimeType::Jpeg,
                data: &[0u8; 10],
            };

            tags.set_album_cover(cover.clone());
            assert_eq!(tags.album_cover(), Some(cover));
            tags.remove_album_cover();
            assert!(tags.album_cover().is_none());
            tags.remove_album_cover();

            tags.set_genre("foo song genre");
            assert_eq!(tags.genre(), Some("foo song genre"));
            tags.remove_genre();
            assert!(tags.genre().is_none());
            tags.remove_genre();

            tags.set_compilation(true);
            assert_eq!(tags.compilation(), true);
            tags.remove_compilation();
            assert!(!tags.compilation());

            tags.set_comment("foo song comment".to_string());
            assert_eq!(tags.comment(), Some("foo song comment"));
            tags.remove_comment();
            assert!(tags.comment().is_none());
            tags.remove_comment();
        }
    };
}

test_file!(test_mp3, "assets/a.mp3");
test_file!(test_m4a, "assets/a.m4a");
test_file!(test_flac, "assets/a.flac");
test_file!(test_wav, "assets/a.wav");
test_file!(test_aiff, "assets/a.aif");

#[test]
fn test_mp3_id3v1_only() {
    use std::io::Write;
    let mut trailer = b"TAG".to_vec(); // 128-byte ID3v1 trailer, no ID3v2 header
    let field = |v: &mut Vec<u8>, s: &str, n: usize| {
        let b = s.as_bytes();
        v.extend_from_slice(&b[..b.len().min(n)]);
        v.resize(v.len() + n - b.len().min(n), 0);
    };
    field(&mut trailer, "v1 title", 30);
    field(&mut trailer, "v1 artist", 30);
    field(&mut trailer, "v1 album", 30);
    field(&mut trailer, "1999", 4);
    field(&mut trailer, "v1 comment", 28);
    trailer.extend_from_slice(&[0, 7, 17]); // ID3v1.1 track separator/track, genre Rock
    assert_eq!(trailer.len(), 128);
    let mut tmp = Builder::new().suffix(".mp3").tempfile().unwrap();
    tmp.write_all(&[0xFF, 0xFB, 0x90, 0x00]).unwrap();
    tmp.write_all(&trailer).unwrap();
    let tag = Tag::default().read_from_path(tmp.path()).unwrap();
    assert_eq!(tag.title(), Some("v1 title"));
    assert_eq!(tag.artist(), Some("v1 artist"));
}

#[test]
fn test_read_from_path_honours_tag_type() {
    let tmp = Builder::new().suffix(".xyz").tempfile().unwrap();
    fs::copy("assets/a.mp3", &tmp).unwrap();

    let tag = Tag::default()
        .with_tag_type(audiotags::TagType::Id3v2)
        .read_from_path(tmp.path())
        .expect("should use explicit tag type, not file extension");

    assert_eq!(tag.date().unwrap().year, 2013);
}
