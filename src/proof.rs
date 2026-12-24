use crate::error::{Error, Result};
use crate::export::MAX_EXPORT_BYTES;
use crate::mm0::request_statement;
use crate::package;
use crate::request::Request;
use crate::sha256;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;
const MAX_SPEC_BYTES: usize = 64 * 1024 * 1024;
const MAX_MMB_BYTES: usize = 512 * 1024 * 1024;
const BASE_SPEC: &[u8] = include_bytes!("../spec/e1-base.mm0");
const BASE_MM1: &str = include_str!("../mm1/e1-base.mm1");
const MM0_COMMIT: &str = "d2ba6e7d019bdd6134dd89b477becb7fc6e71e43";

fn expected_spec(request_bytes: &[u8]) -> Vec<u8> {
    let mut spec =
        Vec::with_capacity(BASE_SPEC.len() + request_bytes.len().saturating_mul(14) + 256);
    spec.extend_from_slice(BASE_SPEC);
    spec.extend_from_slice(request_statement(request_bytes).as_bytes());
    spec
}

pub fn prove(package_dir: &Path, request_path: &Path, output: &Path) -> Result<()> {
    if output.exists() {
        return Err(Error::invalid(format!(
            "refusing to reuse existing output {}",
            output.display()
        )));
    }
    let request_bytes = package::read(request_path, MAX_REQUEST_BYTES)?;
    let request = Request::parse(&request_bytes)?;
    request.validate()?;
    let export = package::read(&package_dir.join("export.bin"), MAX_EXPORT_BYTES)?;
    if export != request.export {
        return Err(Error::invalid(
            "package bytes differ from the external request",
        ));
    }

    let mm0_root = std::env::var_os("MM0_ROOT")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Error::missing("MM0_ROOT must name the pinned MM0 checkout for proof generation")
        })?;
    let revision = Command::new("git")
        .arg("-C")
        .arg(&mm0_root)
        .arg("rev-parse")
        .arg("HEAD")
        .output()
        .map_err(|e| Error::missing(format!("cannot inspect MM0_ROOT with git: {e}")))?;
    if !revision.status.success() || String::from_utf8_lossy(&revision.stdout).trim() != MM0_COMMIT
    {
        return Err(Error::invalid(format!(
            "MM0_ROOT is not at locked commit {MM0_COMMIT}"
        )));
    }
    let mm0_rs = std::env::var_os("MM0_RS").unwrap_or_else(|| "mm0-rs".into());
    let temp = package::temporary_path(output)?;
    package::remove_if_exists(&temp);
    package::fresh_directory(&temp)?;
    let result: Result<()> = (|| {
        for name in ["peano.mm0", "peano.mm1", "peano_hex.mm0", "peano_hex.mm1"] {
            let source = mm0_root.join("examples").join(name);
            fs::copy(&source, temp.join(name)).map_err(|e| {
                Error::missing(format!(
                    "cannot copy pinned MM0 foundation {}: {e}",
                    source.display()
                ))
            })?;
        }
        fs::copy(mm0_root.join("LICENSE.txt"), temp.join("LICENSE.txt"))
            .map_err(|e| Error::missing(format!("cannot copy pinned MM0 CC0 license: {e}")))?;
        package::write_new(&temp.join("e1-base.mm1"), BASE_MM1.as_bytes())?;
        let mm1 = generate_mm1_proof(&request)?;
        package::write_new(&temp.join("proof.mm1"), mm1.as_bytes())?;
        package::write_new(&temp.join("proof.mm0"), &expected_spec(&request_bytes))?;
        package::write_new(&temp.join("request.bin"), &request_bytes)?;
        let compile = Command::new(&mm0_rs)
            .current_dir(&temp)
            .arg("compile")
            .arg("-W")
            .arg("proof.mm1")
            .arg("proof.mmb")
            .output()
            .map_err(|e| Error::missing(format!("cannot run MM0_RS {:?}: {e}", mm0_rs)))?;
        if !compile.status.success() {
            return Err(Error::invalid(format!(
                "MM1 proof generation failed (untrusted producer):\n{}{}",
                String::from_utf8_lossy(&compile.stdout),
                String::from_utf8_lossy(&compile.stderr)
            )));
        }
        let manifest = format!(
            "profile=e1\nassurance=DERIVATION (identity only)\nrequest_sha256={}\nspec_sha256={}\nmmb_sha256={}\n",
            sha256::hex(&sha256::digest(&request_bytes)),
            sha256::hex(&sha256::digest(&expected_spec(&request_bytes))),
            sha256::hex(&sha256::digest(&package::read(&temp.join("proof.mmb"), MAX_MMB_BYTES)?)),
        );
        package::write_new(&temp.join("manifest.txt"), manifest.as_bytes())?;
        verify(request_path, &temp)?;
        fs::rename(&temp, output)?;
        Ok(())
    })();
    if result.is_err() {
        package::remove_if_exists(&temp);
    }
    result?;
    println!("generated and independently verified {}", output.display());
    Ok(())
}

fn generate_mm1_proof(request: &Request) -> Result<String> {
    crate::mm1::generate(request)
}

pub fn verify(request_path: &Path, proof_dir: &Path) -> Result<()> {
    let request_bytes = package::read(request_path, MAX_REQUEST_BYTES)?;
    let request = Request::parse(&request_bytes)?;
    let identity = request.validate()?;
    let bundled_request = package::read(&proof_dir.join("request.bin"), MAX_REQUEST_BYTES)?;
    if bundled_request != request_bytes {
        return Err(Error::invalid(
            "proof bundle request differs from the caller's request",
        ));
    }
    let actual_spec = package::read(&proof_dir.join("proof.mm0"), MAX_SPEC_BYTES)?;
    let expected_spec = expected_spec(&request_bytes);
    if actual_spec != expected_spec {
        return Err(Error::invalid(
            "proof.mm0 differs from the fixed E1 theory plus the exact request; added axioms/declarations and changed claims are refused",
        ));
    }
    package::read(&proof_dir.join("proof.mmb"), MAX_MMB_BYTES)?;
    let mm0_c = std::env::var_os("MM0_C").unwrap_or_else(|| "mm0-c".into());
    let mut child = Command::new(&mm0_c)
        .arg(proof_dir.join("proof.mmb"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::missing(format!("cannot run parser-enabled MM0_C {:?}: {e}", mm0_c)))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| Error::internal("cannot open MM0 verifier stdin"))?;
    let writer = std::thread::spawn(move || stdin.write_all(&expected_spec));
    let output = child.wait_with_output()?;
    let write_result = writer
        .join()
        .map_err(|_| Error::internal("MM0 specification writer panicked"))?;
    write_result?;
    if !output.status.success() {
        return Err(Error::invalid(format!(
            "independent MM0 verifier rejected the exact request (status {}):\n{}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    println!(
        "VERIFIED DERIVATION profile=e1 root={} item={}",
        request.root_name, request.item_number
    );
    println!("type=Pi(Type 0, Pi(Var 0, Var 1)) body=Lam(Lam(Var 0))");
    println!("closure=selected root only; earlier records parsed, not derivation-checked");
    println!(
        "interface_sha256={}",
        sha256::hex(&sha256::digest(&identity.interface_message))
    );
    println!("antt_assumptions=none; mm0_foundation=Peano + peano_hex encoding axioms");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specification_changes_with_every_request_byte() {
        let a = expected_spec(&[1]);
        let b = expected_spec(&[2]);
        assert_ne!(a, b);
        assert!(a.starts_with(BASE_SPEC));
    }
}
