use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=lib/index.js");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("lib.js");
    fs::copy("lib/index.js", &out).expect("failed to copy lib/index.js");
}
