use std::io::{Cursor, Write};

use wapuku_model::polars_df::load_zip;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn csv_archive(compression: CompressionMethod) -> Vec<u8> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(compression);
    archive.start_file("dataset.csv", options).unwrap();
    archive.write_all(b"id,value\n1,10\n2,20\n").unwrap();
    archive.finish().unwrap().into_inner()
}

#[test]
fn loads_stored_and_deflated_csv_archives() {
    for compression in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let frames = load_zip(Box::new(csv_archive(compression))).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].1, "dataset.csv");
        assert_eq!(frames[0].0.shape(), (2, 2));
    }
}

#[test]
fn rejects_mismatched_local_and_central_filenames() {
    let mut bytes = csv_archive(CompressionMethod::Deflated);
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    // The local filename follows the fixed 30-byte local file header.
    assert_eq!(&bytes[30..41], b"dataset.csv");
    bytes[30] = b'x';

    assert!(load_zip(Box::new(bytes)).is_err());
}
