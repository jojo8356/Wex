use std::{fs, path::Path, process::Command};

use super::{WasmBuildError, WasmBuildOutput, WasmPlan};

/// Writes a generated Rust crate to disk and compiles it to `wasm32-unknown-unknown`.
pub fn build_wasm_plan(
    plan: &WasmPlan,
    out_dir: impl AsRef<Path>,
) -> Result<WasmBuildOutput, WasmBuildError> {
    let out_dir = out_dir.as_ref();
    let src_dir = out_dir.join("src");
    fs::create_dir_all(&src_dir).map_err(io_error)?;
    fs::write(out_dir.join("Cargo.toml"), &plan.cargo_toml).map_err(io_error)?;
    fs::write(src_dir.join("lib.rs"), &plan.lib_rs).map_err(io_error)?;

    let output = Command::new("cargo")
        .arg("build")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .arg("--release")
        .current_dir(out_dir)
        .output()
        .map_err(io_error)?;

    if !output.status.success() {
        return Err(WasmBuildError::BuildFailed {
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }

    Ok(WasmBuildOutput {
        wasm_path: out_dir
            .join("target")
            .join("wasm32-unknown-unknown")
            .join("release")
            .join(format!("{}.wasm", plan.crate_name)),
    })
}

// Converts filesystem and process launch failures into Wasm build errors.
fn io_error(err: std::io::Error) -> WasmBuildError {
    WasmBuildError::Io {
        message: err.to_string(),
    }
}
