use crate::ffi;
use std::fs;

static LIB_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/lib.js"));

pub fn print(scope: &mut v8::PinScope, args: v8::FunctionCallbackArguments, _rv: v8::ReturnValue) {
    println!("{}", args.get(0).to_rust_string_lossy(scope));
}

pub fn read_file(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = args.get(0).to_rust_string_lossy(scope);

    match fs::read(&path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let text = v8::String::new(scope, &text).unwrap();
            rv.set(text.into());
        }
        Err(err) => {
            let message = format!("{err}, open '{path}'");
            let message = v8::String::new(scope, &message).unwrap();
            let error = v8::Exception::error(scope, message);
            scope.throw_exception(error);
        }
    }
}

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
