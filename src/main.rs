use clap::Parser;
use oxc::{allocator::Allocator, span::SourceType};
use oxc_codegen::Codegen;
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

fn main() {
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

    let allocator = Allocator::default();
    let globals = oxc::parser::Parser::new(&allocator, GLOBALS_JS, SourceType::default()).parse();
    let parsed =
        oxc::parser::Parser::new(&allocator, contents.as_str(), SourceType::default()).parse();

    let globals_ast = globals.program;
    let globals_js = Codegen::new().build(&globals_ast).code;

    let ast = parsed.program;
    let js = Codegen::new().build(&ast).code;

    let globals_code = v8::String::new(scope, &globals_js).unwrap();
    let globals_script = v8::Script::compile(scope, globals_code, None).unwrap();
    globals_script.run(scope).unwrap();

    let code = v8::String::new(scope, &js).unwrap();
    let script = v8::Script::compile(scope, code, None).unwrap();
    let result = script.run(scope).unwrap();
    let result = result.to_string(scope).unwrap();
    println!("{}", result.to_rust_string_lossy(scope));
}
