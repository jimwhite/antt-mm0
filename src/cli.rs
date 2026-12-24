use crate::error::{Error, Result};
use crate::export::{ExportFile, MAX_EXPORT_BYTES};
use crate::package;
use crate::proof;
use crate::request::Request;
use crate::sha256;
use std::path::{Path, PathBuf};

pub fn run(args: impl IntoIterator<Item = String>) -> Result<()> {
    let mut args = args.into_iter();
    let command = args.next().unwrap_or_else(|| "help".into());
    let rest: Vec<String> = args.collect();
    match command.as_str() {
        "capture" => capture(&rest),
        "request" => request(&rest),
        "prove" => prove(&rest),
        "verify" => verify(&rest),
        "inspect" => inspect(&rest),
        "diff" => diff(&rest),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(Error::malformed(format!(
            "unknown command {other:?}; use --help"
        ))),
    }
}

fn print_help() {
    println!(
        "antt-mm0 — independent MM0 verification for a narrow AnTT E1 profile\n\
\n\
antt-mm0 capture --format antt-export --input INPUT --output PACKAGE\n\
antt-mm0 request --package PACKAGE --root NAME --item-number N --output REQUEST\n\
antt-mm0 prove --package PACKAGE --request REQUEST --profile e1 -o OUTDIR\n\
antt-mm0 verify --request REQUEST --proof OUTDIR\n\
antt-mm0 inspect --proof OUTDIR --show-assumptions --show-rule-coverage\n\
antt-mm0 diff --package PACKAGE --reference both --report REPORT\n\
\n\
The request command is an explicit caller convenience, not an independent claim.\n\
Review the request and source contract before using it. MM0_C selects the parser-enabled\n\
C verifier. MM0_RS and MM0_ROOT select the MM1 compiler and pinned examples for prove.\n\
Exit statuses: 2 malformed, 3 invalid proof/claim, 4 unsupported/policy,\n\
5 missing dependency, 6 resource exhausted, 7 internal error."
    );
}

#[derive(Default)]
struct Options {
    values: std::collections::BTreeMap<String, String>,
    flags: std::collections::BTreeSet<String>,
}

fn options(args: &[String], allowed: &[&str], flags: &[&str]) -> Result<Options> {
    let mut out = Options::default();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if flags.contains(&key.as_str()) {
            out.flags.insert(key.clone());
            i += 1;
        } else if allowed.contains(&key.as_str()) {
            let value = args
                .get(i + 1)
                .ok_or_else(|| Error::malformed(format!("{key} needs a value")))?;
            if out.values.insert(key.clone(), value.clone()).is_some() {
                return Err(Error::malformed(format!("repeated option {key}")));
            }
            i += 2;
        } else {
            return Err(Error::malformed(format!("unexpected argument {key:?}")));
        }
    }
    Ok(out)
}

fn required<'a>(options: &'a Options, key: &str) -> Result<&'a str> {
    options
        .values
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| Error::malformed(format!("missing {key}")))
}

fn capture(args: &[String]) -> Result<()> {
    let options = options(args, &["--format", "--input", "--output"], &[])?;
    if required(&options, "--format")? != "antt-export" {
        return Err(Error::unsupported("only --format antt-export is supported"));
    }
    let input = Path::new(required(&options, "--input")?);
    let output = Path::new(required(&options, "--output")?);
    if output.exists() {
        return Err(Error::invalid(format!(
            "refusing to reuse existing output {}",
            output.display()
        )));
    }
    let bytes = package::read(input, MAX_EXPORT_BYTES)?;
    let file = ExportFile::parse(&bytes)?;
    if file.encode()? != bytes {
        return Err(Error::internal(
            "export parser/re-encoder is not byte-exact",
        ));
    }
    let temp = package::temporary_path(output)?;
    package::remove_if_exists(&temp);
    package::fresh_directory(&temp)?;
    let result: Result<()> = (|| {
        package::write_new(&temp.join("export.bin"), &bytes)?;
        let manifest = format!(
            "format=antt-export\nschema=antt stored items 2\nprofile=e1-capture-only\nbytes={}\nsha256={}\nbuild={}\nclean={}\nitems={}\n",
            bytes.len(), sha256::hex(&sha256::digest(&bytes)), file.build, file.clean, file.items.len()
        );
        package::write_new(&temp.join("manifest.txt"), manifest.as_bytes())?;
        std::fs::rename(&temp, output)?;
        Ok(())
    })();
    if result.is_err() {
        package::remove_if_exists(&temp);
    }
    result?;
    println!(
        "captured {} bytes, {} items; producer consistency only (not a derivation proof)",
        bytes.len(),
        file.items.len()
    );
    Ok(())
}

fn request(args: &[String]) -> Result<()> {
    let options = options(
        args,
        &["--package", "--root", "--item-number", "--output"],
        &[],
    )?;
    let package_dir = Path::new(required(&options, "--package")?);
    let root = required(&options, "--root")?;
    let item_number = required(&options, "--item-number")?
        .parse::<u32>()
        .map_err(|_| Error::malformed("--item-number must be a u32"))?;
    let output = Path::new(required(&options, "--output")?);
    let export = package::read(&package_dir.join("export.bin"), MAX_EXPORT_BYTES)?;
    let file = ExportFile::parse(&export)?;
    let request = Request::from_identity(export, &file, root, item_number)?;
    let bytes = request.encode()?;
    package::write_new(output, &bytes)?;
    println!(
        "wrote exact E1 request for {root:?} (item {item_number}); caller review is still required"
    );
    Ok(())
}

fn prove(args: &[String]) -> Result<()> {
    let options = options(args, &["--package", "--request", "--profile", "-o"], &[])?;
    if required(&options, "--profile")? != "e1" {
        return Err(Error::unsupported("only the e1 profile is available"));
    }
    proof::prove(
        Path::new(required(&options, "--package")?),
        Path::new(required(&options, "--request")?),
        Path::new(required(&options, "-o")?),
    )
}

fn verify(args: &[String]) -> Result<()> {
    let options = options(args, &["--request", "--proof"], &[])?;
    proof::verify(
        Path::new(required(&options, "--request")?),
        Path::new(required(&options, "--proof")?),
    )
}

fn inspect(args: &[String]) -> Result<()> {
    let options = options(
        args,
        &["--proof"],
        &["--show-assumptions", "--show-rule-coverage"],
    )?;
    let proof_dir = PathBuf::from(required(&options, "--proof")?);
    let bytes = package::read(&proof_dir.join("request.bin"), proof::MAX_REQUEST_BYTES)?;
    let request = Request::parse(&bytes)?;
    let identity = request.validate()?;
    println!(
        "profile=e1\nassurance=DERIVATION (E1 only; run verify before relying on this bundle)"
    );
    println!(
        "root={} item={} export_bytes={}",
        request.root_name,
        request.item_number,
        request.export.len()
    );
    println!("closure=selected root only; earlier records parsed, not derivation-checked");
    println!(
        "interface_sha256={}",
        sha256::hex(&sha256::digest(&identity.interface_message))
    );
    println!(
        "body_sha256={}",
        sha256::hex(&sha256::digest(&identity.body_message))
    );
    if options.flags.contains("--show-assumptions") {
        println!("antt_assumptions=none in selected closure (strict admission=1, no mentions)");
        println!(
            "mm0_foundation=Peano + peano_hex byte/string encoding axioms (reported separately)"
        );
    }
    if options.flags.contains("--show-rule-coverage") {
        println!("rules=T4.1,T4.2,P1.f,P1.i,J9.v1,J9.w2,R1 (identity-only instances)");
        println!(
            "unsupported=all other AnTT rules, including application/conversion in this E1 profile"
        );
    }
    Ok(())
}

fn diff(args: &[String]) -> Result<()> {
    let options = options(args, &["--package", "--reference", "--report"], &[])?;
    let reference = required(&options, "--reference")?;
    if !matches!(reference, "both" | "new") {
        return Err(Error::unsupported(
            "differential reference must be 'both' or 'new'",
        ));
    }
    let package_dir = Path::new(required(&options, "--package")?);
    let source = package_dir.join("source.core.antt");
    package::read(&source, MAX_EXPORT_BYTES)?;
    let report_path = Path::new(required(&options, "--report")?);
    let antt_core = std::env::var_os("ANTT_CORE").unwrap_or_else(|| "antt-core".into());
    let output = std::process::Command::new(&antt_core)
        .arg("--kernel")
        .arg(reference)
        .arg(&source)
        .output()
        .map_err(|e| Error::missing(format!("cannot run ANTT_CORE {:?}: {e}", antt_core)))?;
    let report = format!(
        "differential_oracle=antt-core --kernel {reference}\nsource={}\nstatus={}\nstdout:\n{}\nstderr:\n{}\n",
        source.display(), output.status,
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr),
    );
    package::write_new(report_path, report.as_bytes())?;
    if !output.status.success() {
        return Err(Error::invalid(format!(
            "upstream differential kernels rejected {}; see {}",
            source.display(),
            report_path.display()
        )));
    }
    println!(
        "upstream {reference}-kernel oracle accepted; not MM0 soundness evidence (report {})",
        report_path.display()
    );
    Ok(())
}
