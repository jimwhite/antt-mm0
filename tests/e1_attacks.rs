use antt_mm0::error::Exit;
use antt_mm0::export::ExportFile;
use antt_mm0::request::Request;
use std::path::Path;

fn original() -> (Vec<u8>, ExportFile, Request) {
    let export = std::fs::read(Path::new("fixtures/e1/package/export.bin")).unwrap();
    let file = ExportFile::parse(&export).unwrap();
    let request = Request::from_identity(export.clone(), &file, "id", 7).unwrap();
    (export, file, request)
}

fn repack(mut file: ExportFile, change: impl FnOnce(&mut ExportFile)) -> Vec<u8> {
    change(&mut file);
    let bytes = file.encode().unwrap();
    // Container shape, UTF-8, names, ordering, and all producer hashes remain valid.
    ExportFile::parse(&bytes).unwrap();
    bytes
}

fn change_last_var(file: &mut ExportFile, message: usize, index: u32, backref: bool) {
    let item = &mut file.items[7];
    let bytes = &mut item.messages[message];
    assert!(bytes.len() > 6);
    let tag = bytes.len() - 6;
    assert_eq!(bytes[tag], 1, "last raw node must be a variable");
    assert_eq!(bytes[bytes.len() - 1], 255);
    bytes[tag] = if backref { 0 } else { 1 };
    bytes[tag + 1..tag + 5].copy_from_slice(&index.to_le_bytes());
    item.recompute_digest(message).unwrap();
}

fn reject(export: Vec<u8>, template: &Request, expected: Exit) {
    let request = Request {
        export,
        ..template.clone()
    };
    let error = request.validate().unwrap_err();
    assert_eq!(error.exit, expected, "wrong rejection: {error}");
}

#[test]
fn malformed_backref_is_rejected() {
    let (_, file, request) = original();
    let attack = repack(file, |file| change_last_var(file, 0, 0, true));
    reject(attack, &request, Exit::Malformed);
}

#[test]
fn bad_binder_with_recomputed_hash_is_rejected() {
    let (_, file, request) = original();
    let attack = repack(file, |file| change_last_var(file, 1, 1, false));
    reject(attack, &request, Exit::Invalid);
}

#[test]
fn wrong_type_with_recomputed_hash_is_rejected() {
    let (_, file, request) = original();
    let attack = repack(file, |file| change_last_var(file, 0, 0, false));
    reject(attack, &request, Exit::Invalid);
}

#[test]
fn unresolved_root_and_dependency_are_rejected() {
    let (_, file, request) = original();
    let mut wrong_root = request.clone();
    wrong_root.root_name = "missing".into();
    let error = wrong_root.validate().unwrap_err();
    assert_eq!(error.exit, Exit::MissingDependency);

    let attack = repack(file, |file| {
        file.items[7].mentions = vec![0];
        file.items[7].encode_definition_beside().unwrap();
    });
    reject(attack, &request, Exit::MissingDependency);
}

#[test]
fn forged_admission_is_rejected() {
    let (_, file, request) = original();
    let attack = repack(file, |file| file.items[7].admission = 3);
    reject(attack, &request, Exit::Unsupported);
}

#[test]
fn renamed_repack_does_not_launder_a_bad_body() {
    let (_, file, request) = original();
    let attack = repack(file, |file| {
        file.items[7].name = "id_repacked".into();
        change_last_var(file, 1, 1, false);
    });
    let mut repacked_request = request;
    repacked_request.root_name = "id_repacked".into();
    reject(attack, &repacked_request, Exit::Invalid);
}
