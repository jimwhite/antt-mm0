use antt_mm0::error::Exit;
use antt_mm0::export::{checked_identity, ExportFile};

fn golden() -> Vec<u8> {
    let text = include_str!("../fixtures/upstream/vectors.file.txt");
    let mut bytes = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        assert!(line.len() <= 128 && line.len() % 2 == 0);
        for pair in line.as_bytes().chunks_exact(2) {
            let hex = std::str::from_utf8(pair).unwrap();
            bytes.push(u8::from_str_radix(hex, 16).unwrap());
        }
    }
    bytes
}

#[test]
fn complete_upstream_session_is_byte_exact() {
    let bytes = golden();
    assert_eq!(bytes.len(), 9_646);
    let file = ExportFile::parse(&bytes).unwrap();
    assert_eq!(file.items.len(), 16);
    assert!(file.clean);
    assert_eq!(file.encode().unwrap(), bytes);
}

#[test]
fn polymorphic_golden_identity_is_not_mislabeled_e1() {
    let file = ExportFile::parse(&golden()).unwrap();
    let error = checked_identity(&file, "id", 7).unwrap_err();
    assert_eq!(error.exit, Exit::Unsupported);
    assert!(error.message.contains("level parameters") || error.message.contains("monomorphic"));
}
