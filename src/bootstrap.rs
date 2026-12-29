use crate::ffi;
use crate::native::{console, fs, path, process, vm};

static LIB_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/lib.js"));

pub fn install_builtins(scope: &mut v8::PinScope) {
    let native = v8::Object::new(scope);

    // Console global
    ffi::register(scope, native, "print", console::print);

    // Minimal implementation of Node.js' "fs"
    ffi::register(scope, native, "readFile", fs::read_file);
    ffi::register(scope, native, "stat", fs::stat);

    // Minimal implementation of Node.js' "path"
    ffi::register(scope, native, "realPath", path::real_path);

    // Minimal implementation of Node.js' "process"
    ffi::register(scope, native, "cwd", process::cwd);

    // JS to V8's JIT compiler
    ffi::register(scope, native, "compileFunction", vm::compile_function);

    let source = v8::String::new(scope, LIB_JS).unwrap();
    let script = v8::Script::compile(scope, source, None).unwrap();
    let result = script.run(scope).unwrap();
    let bootstrap: v8::Local<v8::Function> = result.try_into().unwrap();

    let this = v8::undefined(scope);
    bootstrap
        .call(scope, this.into(), &[native.into()])
        .unwrap();
}
