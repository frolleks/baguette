pub fn cwd(
    scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    match std::env::current_dir() {
        Ok(dir) => {
            let dir = v8::String::new(scope, &dir.to_string_lossy()).unwrap();
            rv.set(dir.into());
        }
        Err(err) => {
            let message = format!("{err}, getcwd");
            let message = v8::String::new(scope, &message).unwrap();
            let error = v8::Exception::error(scope, message);
            scope.throw_exception(error);
        }
    }
}
