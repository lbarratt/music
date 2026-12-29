//! Bazel provides PLAYER_CLIENT through the rules_js target. Keep direct
//! Cargo builds on the same pinned compiler and compile outside the sources.
use std::{env, path::PathBuf, process::Command};

fn main() {
    let package = PathBuf::from("../../packages/player-client");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    for input in [
        "src",
        "tsconfig.json",
        "package.json",
        "../../pnpm-lock.yaml",
    ] {
        println!("cargo:rerun-if-changed={}", package.join(input).display());
    }

    let compiler = package.join("node_modules/typescript/bin/tsc");

    assert!(
        compiler.is_file(),
        "Run pnpm install --frozen-lockfile for Cargo builds or use bazel build //:music"
    );

    let status = Command::new("node")
        .arg(compiler)
        .arg("--project")
        .arg(package)
        .arg("--outDir")
        .arg(&out)
        .status()
        .expect("Node is required to compile @music/player-client");

    assert!(status.success(), "TypeScript build failed");
    println!(
        "cargo:rustc-env=PLAYER_CLIENT={}",
        out.join("index.mjs").display()
    );
}
