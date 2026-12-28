use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=js");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("globals.js");
    let status = Command::new("node_modules/.bin/esbuild")
        .args([
            "src/globals/index.js",
            "--bundle",
            "--format=iife",
            "--platform=neutral",
        ])
        .arg(format!("--outfile={}", out.display()))
        .status()
        .expect("esbuild not found, run npm install");
    assert!(status.success(), "bundling globals failed");
}
