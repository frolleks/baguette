mod engine;
mod ffi;
mod native;

use clap::Parser;
use std::fs;

use crate::native::install_builtins;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "it runs JavaScript",
    long_about = "A JavaScript runtime that only implements console"
)]
struct Args {
    file: String,
}

fn main() {
    let args = Args::parse();
    let platform = v8::new_default_platform(0, false).make_shared();

    v8::V8::initialize_platform(platform);
    v8::V8::initialize();

    let isolate = &mut v8::Isolate::new(v8::CreateParams::default());

    v8::scope!(let handle_scope, isolate);
    let context = v8::Context::new(handle_scope, Default::default());
    let scope = &mut v8::ContextScope::new(handle_scope, context);

    let contents = fs::read_to_string(args.file).expect("Cannot read file");

    install_builtins(scope);

    // user code
    v8::tc_scope!(let tc, scope);
    let source = v8::String::new(tc, contents.as_str()).unwrap();
    let ok = match v8::Script::compile(tc, source, None) {
        Some(script) => script.run(tc).is_some(),
        None => false,
    };

    if !ok {
        if let Some(error) = tc.exception() {
            eprintln!("Uncaught {}", error.to_rust_string_lossy(tc));
        }
        std::process::exit(1);
    }
}
