use antt_mm0::mm1;
use antt_mm0::request::Request;

#[test]
fn real_capture_generates_flat_direct_consumption_evidence() {
    let bytes = include_bytes!("../fixtures/e1/request.bin");
    let request = Request::parse(bytes).unwrap();
    let script = mm1::generate(&request).unwrap();
    assert!(script.contains("RequestValid_intro parse_e1_request parse_e1_export"));
    assert!(script.contains("TakeN_S"));
    assert!(script.contains("StrLen_cons"));
    assert!(script.contains("RawTerm_type"));
    assert!(
        !script.contains("sadd"),
        "proof must not rely on string append normalization"
    );
    assert!(script.len() > 10_000);
    eprintln!("generated MM1 evidence: {} bytes", script.len());
}
