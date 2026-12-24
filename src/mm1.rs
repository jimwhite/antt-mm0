use crate::error::{Error, Result};
use crate::export::{ExportFile, Item};
use crate::mm0::{char_expression, string_expression, RAW_IDENTITY_BODY, RAW_IDENTITY_TYPE};
use crate::request::Request;
use std::fmt::Write;

const NORM: &str = ",norm_num";

fn app(name: &str, args: impl IntoIterator<Item = String>) -> String {
    let args = args.into_iter().collect::<Vec<_>>().join(" ");
    if args.is_empty() {
        format!("({name})")
    } else {
        format!("({name} {args})")
    }
}

fn norm_const(n: u64) -> String {
    if n < 10 {
        app("eqtr", [NORM.into(), app("eqcom", [format!("dec{n}")])])
    } else {
        NORM.into()
    }
}

fn hex_num(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    if n < 16 {
        return format!("x{n:x}");
    }
    let mut digits = Vec::new();
    while n > 0 {
        digits.push(n & 15);
        n >>= 4;
    }
    let mut out = format!("x{:x}", digits.pop().expect("nonzero"));
    for digit in digits.into_iter().rev() {
        let _ = write!(out, " :x x{digit:x}");
    }
    out
}

fn little_endian_expr(bytes: &[u8]) -> String {
    let mut out = format!(
        "({})",
        char_expression(*bytes.last().expect("nonempty integer"))
    );
    for &byte in bytes[..bytes.len() - 1].iter().rev() {
        out = format!("({}) + (16 * 16) * ({out})", char_expression(byte));
    }
    out
}

fn le_numeric_proof(bytes: &[u8], expander: &str) -> String {
    let n = bytes
        .iter()
        .rev()
        .fold(0u64, |value, &byte| (value << 8) | byte as u64);
    let numeric = if n < 10 {
        norm_const(n)
    } else {
        format!(
            "{{,norm_num : $ {} = {} $}}",
            little_endian_expr(bytes),
            hex_num(n)
        )
    };
    app("eqtr", [expander.into(), numeric])
}

fn u32_proof(n: u32) -> String {
    app(
        "U32_intro",
        [
            "U8_cons".into(),
            "U8_cons".into(),
            "U8_cons".into(),
            "U8_cons".into(),
            le_numeric_proof(&n.to_le_bytes(), "u32le_expand"),
        ],
    )
}

fn u64_proof(n: u64) -> String {
    let mut args = vec!["U8_cons".into(); 8];
    args.push(le_numeric_proof(&n.to_le_bytes(), "u64le_expand"));
    app("U64_intro", args)
}

fn unary_nest(name: &str, base: &str, n: usize) -> String {
    let mut proof = String::with_capacity(n.saturating_mul(name.len() + 4) + base.len());
    for _ in 0..n {
        let _ = write!(proof, "({name} ");
    }
    proof.push_str(base);
    for _ in 0..n {
        proof.push(')');
    }
    proof
}

fn take_proof(n: usize) -> String {
    const CHUNK: usize = 64;
    let mut proof = "TakeN_0".to_owned();
    let mut remaining = n;
    while remaining > 0 {
        let before = n - remaining;
        let chunk = remaining.min(CHUNK);
        proof = unary_nest("TakeN_S", &proof, chunk);
        remaining -= chunk;
        if n >= 10 {
            let equality = format!(
                "{{,norm_num : $ {} = {} $}}",
                unary_nest("suc", &format!("({})", hex_num(before as u64)), chunk),
                hex_num((before + chunk) as u64)
            );
            proof = app("TakeN_cast", [equality, proof]);
        }
    }
    proof
}

fn str_len_proof(n: usize) -> String {
    unary_nest("StrLen_cons", "StrLen_0", n)
}

fn exact_proof(n: usize) -> String {
    app(
        "Exact_intro",
        [str_len_proof(n), unary_nest("TakeN_S", "TakeN_0", n)],
    )
}

fn bytes_field_proof(n: usize) -> String {
    app("BytesField_intro", [u64_proof(n as u64), take_proof(n)])
}

fn printable_proof(bytes: &[u8]) -> Result<String> {
    if bytes.iter().any(|&b| b >= 128) {
        return Err(Error::unsupported(
            "E1 formal strings must be ASCII (valid UTF-8)",
        ));
    }
    let mut proof = "PrintableStr_0".to_owned();
    for _ in bytes {
        proof = app(
            "PrintableStr_cons",
            [app("Printable_intro", [NORM.into()]), proof],
        );
    }
    Ok(proof)
}

fn str_field_proof(bytes: &[u8]) -> Result<String> {
    Ok(app(
        "StrField_intro",
        [bytes_field_proof(bytes.len()), printable_proof(bytes)?],
    ))
}

fn def_item_proof(item: &Item) -> Result<String> {
    if item.kind != 1 || item.messages.len() != 2 || item.digests.len() != 2 {
        return Err(Error::unsupported(
            "E1 formal item parser accepts whole definitions only",
        ));
    }
    Ok(app(
        "DefItem_intro",
        [
            "U8_cons".into(),
            norm_const(1),
            str_field_proof(item.name.as_bytes())?,
            u32_proof(item.number),
            "U8_cons".into(),
            unary_nest("TakeN_S", "TakeN_0", 32),
            bytes_field_proof(item.messages[0].len()),
            unary_nest("TakeN_S", "TakeN_0", 32),
            bytes_field_proof(item.messages[1].len()),
            bytes_field_proof(item.beside.len()),
        ],
    ))
}

fn prefix_proof(file: &ExportFile, root: usize) -> Result<String> {
    let mut proof = "PrefixItems_0".to_owned();
    for item in &file.items[..root] {
        proof = app("PrefixItems_succ", [proof, def_item_proof(item)?]);
    }
    Ok(proof)
}

fn strict_beside_proof() -> String {
    app("StrictBeside_intro", [u32_proof(0), u32_proof(0)])
}

fn export_proof(file: &ExportFile, root: usize) -> Result<String> {
    let header = app(
        "Header_intro",
        [
            str_field_proof(b"antt stored items 2")?,
            str_field_proof(file.build.as_bytes())?,
            str_field_proof(file.made_by.as_bytes())?,
            "U8_cons".into(),
            norm_const(1),
            u32_proof(file.items.len() as u32),
        ],
    );
    Ok(app(
        "E1Export_intro",
        [
            header,
            prefix_proof(file, root)?,
            def_item_proof(&file.items[root])?,
            norm_const(1),
            strict_beside_proof(),
        ],
    ))
}

fn request_proof(request: &Request) -> Result<String> {
    Ok(app(
        "RequestFields_intro",
        [
            exact_proof(16),
            u32_proof(1),
            norm_const(1),
            "U8_cons".into(),
            norm_const(1),
            "U8_cons".into(),
            norm_const(0),
            u32_proof(request.item_number),
            str_field_proof(request.root_name.as_bytes())?,
            bytes_field_proof(request.export.len()),
            bytes_field_proof(request.interface_message.len()),
            bytes_field_proof(request.body_message.len()),
        ],
    ))
}

fn idx_proof(index: u32) -> String {
    unary_nest("IdxNat_succ", "IdxNat_zero", index as usize)
}

fn raw_var(index: u32) -> String {
    app(
        "RawTerm_var",
        [
            "U8_cons".into(),
            norm_const(1),
            u32_proof(index),
            idx_proof(index),
        ],
    )
}

fn raw_type0() -> String {
    app(
        "RawTerm_type",
        [
            "U8_cons".into(),
            norm_const(5),
            u64_proof(0),
            norm_const(0),
            u32_proof(0),
            norm_const(0),
        ],
    )
}

fn raw_pi(domain: String, codomain: String) -> String {
    app(
        "RawTerm_pi",
        ["U8_cons".into(), norm_const(6), domain, codomain],
    )
}

fn raw_lam(body: String) -> String {
    app("RawTerm_lam", ["U8_cons".into(), norm_const(7), body])
}

fn raw_identity_type_proof() -> String {
    raw_pi(raw_type0(), raw_pi(raw_var(0), raw_var(1)))
}

fn raw_identity_body_proof() -> String {
    raw_lam(raw_lam(raw_var(0)))
}

fn theorem(out: &mut String, name: &str, statement: &str, proof: &str) {
    let _ = writeln!(out, "theorem {name}: $ {statement} $ =\n  '{proof};\n");
}

pub fn generate(request: &Request) -> Result<String> {
    let file = ExportFile::parse(&request.export)?;
    let root = request.item_number as usize;
    if root >= file.items.len() || root + 1 != file.items.len() {
        return Err(Error::unsupported(
            "E1 formal profile requires the selected root to be the last item",
        ));
    }
    if file.items.iter().any(|item| item.kind != 1) {
        return Err(Error::unsupported(
            "E1 formal profile requires an all-definition export",
        ));
    }
    if file.items[root].beside != [0; 8] {
        return Err(Error::invalid(
            "E1 root beside fields are not two zero U32 values",
        ));
    }
    let request_bytes = request.encode()?;
    let mut out = String::from("import \"e1-base.mm1\";\n\n");
    out.push_str(
        r#"theorem U8_cons (c: char) (t: string): $ U8 (c ': t) t c $ = 's2nscons;
theorem u32le_expand (a b c d: nat): $ u32le a b c d =
  a + (16 * 16) * (b + (16 * 16) * (c + (16 * 16) * d)) $ = 'eqid;
theorem u64le_expand (a b c d e f g h: nat): $ u64le a b c d e f g h =
  a + (16 * 16) * (b + (16 * 16) * (c + (16 * 16) *
    (d + (16 * 16) * (e + (16 * 16) * (f + (16 * 16) *
    (g + (16 * 16) * h)))))) $ = 'eqid;

"#,
    );
    for (name, bytes) in [
        ("e1_name", request.root_name.as_bytes()),
        ("e1_export", &request.export),
        ("e1_iface", &request.interface_message),
        ("e1_body", &request.body_message),
        ("e1_request", &request_bytes),
    ] {
        let _ = writeln!(
            out,
            "local def {name}: string =\n  $ {} $;\n",
            string_expression(bytes)
        );
    }
    let _ = writeln!(
        out,
        "local def e1_raw_type: raw = $ {RAW_IDENTITY_TYPE} $;\n"
    );
    let _ = writeln!(
        out,
        "local def e1_raw_body: raw = $ {RAW_IDENTITY_BODY} $;\n"
    );
    out.push_str(
        r#"local def e1_ann_inner_type: ann = $ api l0 l0 (avar iz) (avar (isuc iz)) $;
local def e1_ann_type: ann = $ api (lsuc l0) l0 (atype l0) e1_ann_inner_type $;
local def e1_ann_inner_body: ann = $ alam (avar iz) (avar (isuc iz)) (avar iz) $;
local def e1_ann_body: ann = $ alam (atype l0) e1_ann_inner_type e1_ann_inner_body $;

"#,
    );
    theorem(
        &mut out,
        "parse_e1_request",
        &format!(
            "RequestFields e1_request e1_name e1_export e1_iface e1_body {}",
            request.item_number
        ),
        &request_proof(request)?,
    );
    theorem(
        &mut out,
        "parse_e1_export",
        &format!(
            "E1Export e1_export e1_name e1_iface e1_body {}",
            request.item_number
        ),
        &export_proof(&file, root)?,
    );
    theorem(
        &mut out,
        "parse_e1_iface",
        "IfaceMessage e1_iface e1_raw_type",
        &app(
            "IfaceMessage_intro",
            [
                str_field_proof(b"antt def iface")?,
                u32_proof(0),
                norm_const(0),
                raw_identity_type_proof(),
                "U8_cons".into(),
                NORM.into(),
            ],
        ),
    );
    theorem(
        &mut out,
        "parse_e1_body",
        "BodyMessage e1_body e1_raw_body",
        &app(
            "BodyMessage_intro",
            [
                str_field_proof(b"antt def body")?,
                raw_identity_body_proof(),
                "U8_cons".into(),
                NORM.into(),
            ],
        ),
    );

    theorem(
        &mut out,
        "erase_e1_inner_type",
        "Erase e1_ann_inner_type (rpi (rvar iz) (rvar (isuc iz)))",
        &app("Erase_pi", ["Erase_var".into(), "Erase_var".into()]),
    );
    theorem(
        &mut out,
        "erase_e1_type",
        "Erase e1_ann_type e1_raw_type",
        &app(
            "Erase_pi",
            ["Erase_type".into(), "erase_e1_inner_type".into()],
        ),
    );
    theorem(
        &mut out,
        "erase_e1_body",
        "Erase e1_ann_body e1_raw_body",
        &app("Erase_lam", [app("Erase_lam", ["Erase_var".into()])]),
    );
    theorem(
        &mut out,
        "lookup_A0",
        "Lookup (cext cempty (atype l0)) iz (atype l0)",
        &app("Lookup_0", ["Shift1_type".into()]),
    );
    theorem(
        &mut out,
        "has_A0",
        "HasType (cext cempty (atype l0)) (avar iz) (atype l0)",
        &app("HasType_var", ["lookup_A0".into()]),
    );
    theorem(
        &mut out,
        "is_A0",
        "IsType (cext cempty (atype l0)) (avar iz) l0",
        &app("IsType_of_HasType", ["has_A0".into()]),
    );
    theorem(
        &mut out,
        "lookup_A1",
        "Lookup (cext (cext cempty (atype l0)) (avar iz)) (isuc iz) (atype l0)",
        &app("Lookup_S", ["lookup_A0".into(), "Shift1_type".into()]),
    );
    theorem(
        &mut out,
        "has_A1",
        "HasType (cext (cext cempty (atype l0)) (avar iz)) (avar (isuc iz)) (atype l0)",
        &app("HasType_var", ["lookup_A1".into()]),
    );
    theorem(
        &mut out,
        "is_A1",
        "IsType (cext (cext cempty (atype l0)) (avar iz)) (avar (isuc iz)) l0",
        &app("IsType_of_HasType", ["has_A1".into()]),
    );
    theorem(
        &mut out,
        "is_e1_inner_type",
        "IsType (cext cempty (atype l0)) e1_ann_inner_type l0",
        &app(
            "IsType_Pi",
            ["is_A0".into(), "is_A1".into(), "LevelMax_0".into()],
        ),
    );
    theorem(
        &mut out,
        "is_e1_type",
        "IsType cempty e1_ann_type (lsuc l0)",
        &app(
            "IsType_Pi",
            [
                "IsType_Type".into(),
                "is_e1_inner_type".into(),
                "LevelMax_S0".into(),
            ],
        ),
    );
    theorem(
        &mut out,
        "lookup_x",
        "Lookup (cext (cext cempty (atype l0)) (avar iz)) iz (avar (isuc iz))",
        &app("Lookup_0", ["Shift1_var".into()]),
    );
    theorem(
        &mut out,
        "has_x",
        "HasType (cext (cext cempty (atype l0)) (avar iz)) (avar iz) (avar (isuc iz))",
        &app("HasType_var", ["lookup_x".into()]),
    );
    theorem(
        &mut out,
        "has_e1_inner_body",
        "HasType (cext cempty (atype l0)) e1_ann_inner_body e1_ann_inner_type",
        &app(
            "HasType_lam",
            [
                "is_A0".into(),
                "is_A1".into(),
                "has_x".into(),
                "LevelMax_0".into(),
            ],
        ),
    );
    theorem(
        &mut out,
        "has_e1_body",
        "HasType cempty e1_ann_body e1_ann_type",
        &app(
            "HasType_lam",
            [
                "IsType_Type".into(),
                "is_e1_inner_type".into(),
                "has_e1_inner_body".into(),
                "LevelMax_S0".into(),
            ],
        ),
    );

    let _ = writeln!(
        out,
        "pub theorem request_valid: $ RequestValid ({}) ({}) ({}) $ =\n  '(RequestValid_intro parse_e1_request parse_e1_export parse_e1_iface parse_e1_body\n    erase_e1_type erase_e1_body is_e1_type has_e1_body);",
        string_expression(&request_bytes), RAW_IDENTITY_TYPE, RAW_IDENTITY_BODY
    );
    Ok(out)
}
