mod engine;

use clap::Parser;
use std::fs;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "it runs JavaScript",
    long_about = "A JavaScript runtime that only implements console"
)]
struct Args {
    file: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let platform = v8::new_default_platform(0, false).make_shared();

    static GLOBALS_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/globals.js"));

    v8::V8::initialize_platform(platform);
    v8::V8::initialize();

    let isolate = &mut v8::Isolate::new(Default::default());

    let scope = std::pin::pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);

    let contents = fs::read_to_string(args.file).expect("Should've been able to read the file");

    engine::run_js(scope, GLOBALS_JS)?;

    let js = engine::to_js(&contents)?;
    let script = engine::run_js(scope, &js)?;

    let result = script.to_string(scope).unwrap();
    println!("{}", result.to_rust_string_lossy(scope));

    Ok(())
}
