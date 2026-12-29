use std::{env, fs, path::Path};
use swc_common::{SourceMap, errors::Handler, sync::Lrc};
use swc_ts_fast_strip::{Options, operate};

const FILES: [&str; 4] = ["index", "fs", "path", "internal/utils"];

fn main() {
    println!("cargo:rerun-if-changed=lib");
    let out_dir = env::var("OUT_DIR").unwrap();

    for name in FILES {
        let input = format!("lib/{name}.ts");
        let source = fs::read_to_string(&input).unwrap_or_else(|e| panic!("{input}: {e}"));

        let cm: Lrc<SourceMap> = Default::default();
        let handler = Handler::with_emitter_writer(Box::new(std::io::stderr()), Some(cm.clone()));
        let options = Options {
            filename: Some(input.clone()),
            ..Default::default()
        };
        let js = operate(&cm, &handler, source, options).unwrap_or_else(|e| panic!("{input}: {e}"));

        let output = Path::new(&out_dir).join(format!("{name}.js"));
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(output, js.code).unwrap();
    }
}
