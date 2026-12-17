/*
 * Errepi Net Rust Bindings
 *
 * Copyright © 2023-2026 Errepi Net S.R.L.
 * Author: Valerio Faiuolo <valerio.faiuolo@errepinet.it>
 *
 * Licensed under the MIT License. See the LICENSE file for details.
 */

use std::path::{Path, PathBuf};

const PROTO_FILES: [&str; 2] = ["cron_bridge.proto", "generic_regs.proto"];
const GENERATED_DIR: &str = "src/generated";
const GENERATED_MODULES: [&str; 2] = ["errepi_cron.rs", "errepi_regs.rs"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=protos/cron_bridge.proto");
    println!("cargo:rerun-if-changed=protos/generic_regs.proto");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR")?);

    let have_protos = PROTO_FILES
        .iter()
        .all(|file| Path::new("protos").join(file).exists());
    let have_protoc = std::process::Command::new("protoc")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false);

    if have_protos && have_protoc {
        // Development build: compile from the protos submodule. The generated
        // modules are copied into src/generated so that consumers can build
        // without the submodule (cargo does not initialize git submodules for
        // git dependencies). Commit the diff when bumping the submodule.
        compile_protos(&out_dir)?;
        sync_generated(&out_dir)?;
    } else {
        // Consumer build: use the pre-generated modules committed in the
        // repository. No protoc and no submodule required.
        for module in GENERATED_MODULES {
            let source = Path::new(GENERATED_DIR).join(module);
            if !source.exists() {
                panic!("missing pre-generated module: {source:?}");
            }
            std::fs::copy(&source, out_dir.join(module))?;
        }
    }
    Ok(())
}

fn compile_protos(out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // Both protos declare `package protos` and each defines an `AppInfo`
    // message. Compile each proto separately to preserve the shared wire
    // package (`protos.CronBridgeService`, `protos.GenericRegsService`) while
    // placing the generated Rust code in distinct output modules.
    for (proto, module) in [
        ("protos/cron_bridge.proto", "errepi_cron.rs"),
        ("protos/generic_regs.proto", "errepi_regs.rs"),
    ] {
        let module_out = out_dir.join(module.trim_end_matches(".rs"));
        std::fs::create_dir_all(&module_out)?;
        tonic_prost_build::configure()
            .out_dir(&module_out)
            .compile_protos(&[proto], &["protos"])?;
        std::fs::copy(module_out.join("protos.rs"), out_dir.join(module))?;
    }
    Ok(())
}

fn sync_generated(out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(GENERATED_DIR)?;
    for module in GENERATED_MODULES {
        std::fs::copy(out_dir.join(module), Path::new(GENERATED_DIR).join(module))?;
    }
    Ok(())
}
