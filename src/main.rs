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

    v8::V8::initialize_platform(platform);
    v8::V8::initialize();

    let isolate = &mut v8::Isolate::new(Default::default());

    let scope = std::pin::pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);

    let globals = fs::read_to_string("./src/globals/console.js").expect("It always works");
    let contents = fs::read_to_string(args.file).expect("Should've been able to read the file");
    let concatenated = globals + &contents;

    let allocator = Allocator::default();
    let parsed =
        oxc::parser::Parser::new(&allocator, concatenated.as_str(), SourceType::default()).parse();
    let ast = parsed.program;
    let js = Codegen::new().build(&ast).code;

    let code = v8::String::new(scope, &js).unwrap();

    let script = v8::Script::compile(scope, code, None).unwrap();
    let result = script.run(scope).unwrap();
    let result = result.to_string(scope).unwrap();
    println!("{}", result.to_rust_string_lossy(scope));
}
