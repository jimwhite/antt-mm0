use antt_mm0::error::Exit;
use antt_mm0::{cli, proof};
use std::path::Path;

fn existing(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("antt-mm0-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir(&path).unwrap();
    path
}

#[test]
fn prove_refuses_stale_output_before_external_tools() {
    let output = existing("stale-proof");
    let error = proof::prove(Path::new("missing"), Path::new("missing"), &output).unwrap_err();
    assert_eq!(error.exit, Exit::Invalid);
    std::fs::remove_dir(output).unwrap();
}

#[test]
fn capture_refuses_stale_output_before_reading_input() {
    let output = existing("stale-capture");
    let error = cli::run([
        "capture".into(),
        "--format".into(),
        "antt-export".into(),
        "--input".into(),
        "missing".into(),
        "--output".into(),
        output.display().to_string(),
    ])
    .unwrap_err();
    assert_eq!(error.exit, Exit::Invalid);
    std::fs::remove_dir(output).unwrap();
}
