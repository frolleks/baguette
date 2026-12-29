use std::fs;

pub fn real_path(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = args.get(0).to_rust_string_lossy(scope);

    match fs::canonicalize(&path) {
        Ok(full) => {
            let full = v8::String::new(scope, &full.to_string_lossy()).unwrap();
            rv.set(full.into());
        }
        Err(err) => {
            let message = format!("{err}, realPath '{path}'");
            let message = v8::String::new(scope, &message).unwrap();
            let error = v8::Exception::error(scope, message);
            scope.throw_exception(error);
        }
    }
}
