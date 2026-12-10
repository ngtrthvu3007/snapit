use std::{fs, path::PathBuf};

use chrono::NaiveDate;
use tauri::ipc::InvokeBody;

use crate::output::{
    OutputLock, default_filename, png_body, with_png_extension, write_png,
};

#[test]
fn filename_format() {
    let time = NaiveDate::from_ymd_opt(2026, 11, 18)
        .unwrap()
        .and_hms_opt(9, 5, 7)
        .unwrap();
    assert_eq!(default_filename(time), "Snapit_2026-11-18_09-05-07.png");
}

#[test]
fn png_extension_added_when_missing() {
    let cases = [
        ("/tmp/foo", "/tmp/foo.png"),
        ("/tmp/foo.png", "/tmp/foo.png"),
        ("/tmp/foo.PNG", "/tmp/foo.PNG"),
        ("/tmp/v1.2", "/tmp/v1.2.png"),
    ];
    for (input, expected) in cases {
        assert_eq!(
            with_png_extension(PathBuf::from(input)),
            PathBuf::from(expected)
        );
    }
}

#[test]
fn implicit_png_extension_does_not_replace_existing_file() {
    let directory =
        std::env::temp_dir().join(format!("snapit-test-output-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let picked = directory.join("screenshot");
    let png = picked.with_extension("png");

    write_png(picked.clone(), b"original").unwrap();
    let result = write_png(picked, b"replacement");
    let preserved = fs::read(&png).unwrap();
    let confirmed = write_png(png.clone(), b"confirmed replacement");
    let replaced = fs::read(png).unwrap();
    fs::remove_dir_all(directory).unwrap();

    assert!(result.unwrap_err().contains("already exists"));
    assert_eq!(preserved, b"original");
    confirmed.unwrap();
    assert_eq!(replaced, b"confirmed replacement");
}

#[test]
fn output_lock_rejects_overlapping_commands_and_can_be_reused() {
    let output = OutputLock::default();
    let lock = output.try_lock().unwrap();
    assert!(output.try_lock().is_none());
    drop(lock);
    assert!(output.try_lock().is_some());
}

#[test]
fn png_body_accepts_raw_and_json_array() {
    assert_eq!(
        png_body(&InvokeBody::Raw(vec![1, 2, 3])).unwrap(),
        vec![1, 2, 3]
    );
    assert_eq!(
        png_body(&InvokeBody::Json(serde_json::json!([1, 2, 3]))).unwrap(),
        vec![1, 2, 3]
    );
    assert!(png_body(&InvokeBody::Json(serde_json::json!({ "bytes": 1 }))).is_err());
}
