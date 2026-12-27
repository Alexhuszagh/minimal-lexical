use minimal_lexical::Float;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn parse_generic<F: Float>(integer: &[u8], fraction: &[u8], exponent: i32) -> F {
    minimal_lexical::parse_float(integer.iter(), fraction.iter(), exponent)
}

#[test]
fn float_remains_nameable_for_builtin_generic_parsing() {
    assert_eq!(parse_generic::<f32>(b"1", b"25", 0), 1.25);
    assert_eq!(parse_generic::<f64>(b"1", b"25", 0), 1.25);
    assert_eq!(parse_generic::<f32>(b"1", b"", 17), 1e17);
    assert_eq!(parse_generic::<f64>(b"1", b"", 37), 1e37);
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[cfg_attr(miri, ignore)]
fn custom_float_is_rejected_at_the_sealed_bound() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let scratch = Scratch(manifest.join("target").join(format!(
        "float-sealed-{}-{}",
        std::process::id(),
        nonce
    )));
    fs::create_dir_all(&scratch.0).unwrap();
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let library = scratch.0.join("libminimal_lexical.rlib");

    // Compile this dependency-free library directly so the fixture always uses
    // this source, rather than an rlib left by another feature configuration.
    let compiled = Command::new(&rustc)
        .arg("--crate-name=minimal_lexical")
        .arg("--crate-type=rlib")
        .arg("--edition=2018")
        .arg("--cfg")
        .arg("feature=\"std\"")
        .arg(manifest.join("src/lib.rs"))
        .arg("-o")
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "library compilation failed: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    // This complete implementation compiled before sealing. Its metadata
    // violates the documented fast-path formula and could make safe parsing
    // index beyond an internal table, before its unsafe method is ever called.
    let rejected = Command::new(&rustc)
        .arg("--edition=2018")
        .arg("--emit=metadata")
        .arg(manifest.join("tests/ui/custom_float.rs"))
        .arg("--extern")
        .arg(format!("minimal_lexical={}", library.display()))
        .arg("--out-dir")
        .arg(&scratch.0)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(!rejected.status.success(), "custom Float implementation compiled");
    assert!(
        stderr.contains("E0277") && stderr.contains("Custom:") && stderr.contains("Sealed"),
        "fixture failed for a reason other than the sealed bound: {}",
        stderr
    );
}
