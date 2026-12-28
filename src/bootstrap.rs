use crate::ffi;
use crate::native::{print, read_file};

static LIB_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/lib.js"));

pub fn install_builtins(scope: &mut v8::PinScope) {
    let native = v8::Object::new(scope);

    ffi::register(scope, native, "print", print);
    ffi::register(scope, native, "readFile", read_file);

    let source = v8::String::new(scope, LIB_JS).unwrap();
    let script = v8::Script::compile(scope, source, None).unwrap();
    let result = script.run(scope).unwrap();
    let bootstrap: v8::Local<v8::Function> = result.try_into().unwrap();

    let this = v8::undefined(scope);
    bootstrap
        .call(scope, this.into(), &[native.into()])
        .unwrap();
}
