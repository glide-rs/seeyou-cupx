use insta::assert_compact_debug_snapshot;
use seeyou_cupx::CupxFile;
use std::io::{Cursor, Read};

#[test]
fn test_westalpen() {
    let (mut cupx, warnings) = CupxFile::from_path("tests/fixtures/westalpen_de.cupx").unwrap();
    assert_eq!(cupx.waypoints().len(), 126);
    assert_eq!(cupx.tasks().len(), 0);
    assert_eq!(warnings.len(), 0);

    let mut image_files = cupx.picture_names().collect::<Vec<_>>();
    image_files.sort();
    insta::assert_debug_snapshot!(image_files);

    let mut reader = cupx.read_picture("2_1034.jpg").unwrap();
    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer).unwrap();
    insta::assert_binary_snapshot!("2_1034.jpg", buffer);
}

#[test]
fn test_ec25_no_pictures_zip() {
    let (cupx, warnings) = CupxFile::from_path("tests/fixtures/EC25_no_pictures_zip.cupx").unwrap();
    assert_eq!(cupx.waypoints().len(), 221);
    assert_eq!(cupx.tasks().len(), 0);
    assert_compact_debug_snapshot!(warnings, @"[NoPicturesArchive]");
    assert_eq!(cupx.picture_names().count(), 0);
}

#[test]
fn test_points_entry_name_case() {
    let original = std::fs::read("tests/fixtures/EC25_no_pictures_zip.cupx").unwrap();

    for name in ["POINTS.cup", "points.cup"] {
        let data = rename_points_entry(&original, name);
        let error = CupxFile::from_reader(Cursor::new(data)).err().unwrap();
        assert_eq!(error.to_string(), "specified file not found in archive");
    }
}

/// Replaces `POINTS.CUP` in all ZIP entry names, including `__MACOSX/._POINTS.CUP`.
fn rename_points_entry(data: &[u8], name: &str) -> Vec<u8> {
    const ORIGINAL_NAME: &[u8] = b"POINTS.CUP";
    assert_eq!(name.len(), ORIGINAL_NAME.len());

    let mut renamed = data.to_vec();
    for offset in memchr::memmem::find_iter(data, ORIGINAL_NAME) {
        renamed[offset..offset + name.len()].copy_from_slice(name.as_bytes());
    }
    renamed
}
