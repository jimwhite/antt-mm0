use std::fmt::Write;

pub const RAW_IDENTITY_TYPE: &str = "rpi rtype (rpi (rvar iz) (rvar (isuc iz)))";
pub const RAW_IDENTITY_BODY: &str = "rlambda (rlambda (rvar iz))";

pub fn char_expression(byte: u8) -> String {
    fn hex(n: u8) -> char {
        b"0123456789abcdef"[n as usize] as char
    }
    format!("ch x{} x{}", hex(byte >> 4), hex(byte & 15))
}

/// Exact right-nested peano_hex string syntax; no hashes or host serialization.
pub fn string_expression(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().saturating_mul(18) + 2);
    for &byte in bytes {
        let _ = write!(out, "({}) ': ", char_expression(byte));
    }
    out.push_str("s0");
    out
}

pub fn request_statement(request: &[u8]) -> String {
    format!(
        "\n-- The sole per-package declaration: the exact external request bytes.\ntheorem request_valid: $ RequestValid ({}) ({}) ({}) $;\n",
        string_expression(request), RAW_IDENTITY_TYPE, RAW_IDENTITY_BODY
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_byte_syntax() {
        assert_eq!(char_expression(0), "ch x0 x0");
        assert_eq!(char_expression(255), "ch xf xf");
        assert_eq!(
            string_expression(&[0x41, 0x00]),
            "(ch x4 x1) ': (ch x0 x0) ': s0"
        );
    }

    #[test]
    fn statement_binds_request_and_raw_judgment() {
        let statement = request_statement(&[1]);
        assert!(statement.contains("RequestValid ((ch x0 x1) ': s0) (rpi"));
        assert!(statement.contains("rlambda (rlambda (rvar iz))"));
    }
}
