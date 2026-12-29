use crate::native::{console, fs, path, process, vm};
use crate::{ffi, typescript};

static LIB_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/index.js"));

fn builtin_source(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let source = match args.get(0).to_rust_string_lossy(scope).as_str() {
        "fs" => include_str!(concat!(env!("OUT_DIR"), "/fs.js")),
        "path" => include_str!(concat!(env!("OUT_DIR"), "/path.js")),
        "internal/utils" => include_str!(concat!(env!("OUT_DIR"), "/internal/utils.js")),
        _ => return, // JavaScript gets undefined
    };
    let source = v8::String::new(scope, source).unwrap();
    rv.set(source.into());
}

pub fn install_builtins(scope: &mut v8::PinScope) {
    let native = v8::Object::new(scope);

    use v8::MapFnTo;

    let api: [(&str, v8::FunctionCallback); 8] = [
        // console
        ("print", console::print.map_fn_to()),
        // fs
        ("readFile", fs::read_file.map_fn_to()),
        ("stat", fs::stat.map_fn_to()),
        ("realPath", path::real_path.map_fn_to()),
        // process
        ("cwd", process::cwd.map_fn_to()),
        // module loader
        ("compileFunction", vm::compile_function.map_fn_to()),
        ("builtinSource", builtin_source.map_fn_to()),
        ("stripTypes", typescript::strip_types.map_fn_to()),
    ];

    for (name, callback) in api {
        ffi::register(scope, native, name, callback);
    }

    let source = v8::String::new(scope, LIB_JS).unwrap();
    let script = v8::Script::compile(scope, source, None).unwrap();
    let result = script.run(scope).unwrap();
    let bootstrap: v8::Local<v8::Function> = result.try_into().unwrap();

    let this = v8::undefined(scope);
    bootstrap
        .call(scope, this.into(), &[native.into()])
        .unwrap();
}
