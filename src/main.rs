mod bootstrap;
mod engine;
mod ffi;
mod native;
mod typescript;
mod utils;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "it runs JavaScript",
    long_about = "A JavaScript runtime that runs JavaScript... duh..."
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

    let file = args.file;
    let code = format!("__runMain({file:?})");

    bootstrap::install_builtins(scope);

    // user code
    if !engine::run_js(scope, &code) {
        std::process::exit(1);
    }
}
