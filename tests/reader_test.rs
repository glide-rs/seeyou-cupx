use insta::assert_compact_debug_snapshot;
use seeyou_cupx::cup::CupFile;
use seeyou_cupx::{CupxFile, CupxWriter, Error};
use std::io::{self, Cursor, Read, Seek, SeekFrom};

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
        let (cupx, _) = CupxFile::from_reader(Cursor::new(data)).unwrap();
        assert_eq!(cupx.waypoints().len(), 221);
    }
}

#[test]
fn test_pictures_eocd_at_chunk_boundary() {
    for distance in 65535..=65541 {
        let data = cupx_with_pictures_eocd_at(distance);
        let (cupx, warnings) = CupxFile::from_reader(Cursor::new(data)).unwrap();

        assert_eq!(warnings.len(), 0, "distance: {distance}");
        assert_eq!(cupx.picture_names().count(), 1, "distance: {distance}");
    }
}

#[test]
fn test_damaged_pictures_central_directory() {
    let mut data = std::fs::read("tests/fixtures/westalpen_de.cupx").unwrap();
    let header_offset = memchr::memmem::find(&data, b"PK\x01\x02").unwrap();
    data[header_offset] = 0;

    let (mut cupx, warnings) = CupxFile::from_reader(Cursor::new(data)).unwrap();
    assert_eq!(cupx.waypoints().len(), 126);
    assert_compact_debug_snapshot!(warnings, @r#"[InvalidPicturesArchive { message: "invalid Zip archive: Unexpected end of zip::format::blocks::ZipCentralEntryBlock" }]"#);
    assert_eq!(cupx.picture_names().count(), 0);
    assert!(cupx.read_picture("2_1034.jpg").is_err());
}

#[test]
fn test_damaged_pictures_central_directory_offset() {
    let mut data = std::fs::read("tests/fixtures/westalpen_de.cupx").unwrap();
    let eocd_offset = memchr::memmem::find(&data, b"PK\x05\x06").unwrap();
    data[eocd_offset + 16..eocd_offset + 20].fill(0xff);

    let (mut cupx, warnings) = CupxFile::from_reader(Cursor::new(data)).unwrap();
    assert_eq!(cupx.waypoints().len(), 126);
    assert_compact_debug_snapshot!(warnings, @r#"[InvalidPicturesArchive { message: "invalid Zip archive: Invalid CDFH offset in EOCD" }]"#);
    assert_eq!(cupx.picture_names().count(), 0);
    assert!(cupx.read_picture("2_1034.jpg").is_err());
}

#[test]
fn test_io_error_in_pictures_archive() {
    let data = CupxWriter::new(&CupFile::default())
        .add_picture("test.jpg", &b"image data"[..])
        .write_to_vec()
        .unwrap();

    let eocd_offset = memchr::memmem::find(&data, b"PK\x05\x06").unwrap();
    let reader = FailingPicturesReader {
        inner: Cursor::new(data),
        points_start: eocd_offset as u64 + 22,
        points_read: false,
    };

    let error = CupxFile::from_reader(reader).err().unwrap();
    assert!(
        matches!(&error, Error::Zip(zip::result::ZipError::Io(e)) if e.to_string() == "disk failure"),
        "unexpected error: {error:?}"
    );
}

/// Fails all reads from the pictures archive once the points archive was read.
struct FailingPicturesReader {
    inner: Cursor<Vec<u8>>,
    points_start: u64,
    points_read: bool,
}

impl Read for FailingPicturesReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.inner.position() >= self.points_start {
            self.points_read = true;
        } else if self.points_read {
            return Err(io::Error::other("disk failure"));
        }
        self.inner.read(buf)
    }
}

impl Seek for FailingPicturesReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// Creates a CUPX file where the end of central directory record (EOCD) of the
/// pictures archive starts `distance` bytes before the end of the file.
///
/// The comment of the points archive pads the file to the required size.
fn cupx_with_pictures_eocd_at(distance: usize) -> Vec<u8> {
    let mut data = CupxWriter::new(&CupFile::default())
        .add_picture("test.jpg", &b"image data"[..])
        .write_to_vec()
        .unwrap();

    let eocd_offset = memchr::memmem::find(&data, b"PK\x05\x06").unwrap();
    let comment_len = eocd_offset + distance - data.len();

    let comment_len_offset = data.len() - 2;
    data[comment_len_offset..].copy_from_slice(&u16::try_from(comment_len).unwrap().to_le_bytes());
    data.resize(data.len() + comment_len, b' ');
    data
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
