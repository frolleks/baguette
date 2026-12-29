pub fn compile_function(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let code = args.get(0).to_string(scope).unwrap();
    let filename = args.get(1);

    let origin = v8::ScriptOrigin::new(
        scope, filename, 0, 0, false, 0, None, false, false, false, None,
    );
    let mut source = v8::script_compiler::Source::new(code, Some(&origin));

    let params = ["exports", "require", "module", "__filename", "__dirname"]
        .map(|name| v8::String::new(scope, name).unwrap());

    // On a syntax error this is None, and V8 throws the error in JavaScript.
    if let Some(func) = v8::script_compiler::compile_function(
        scope,
        &mut source,
        &params,
        &[],
        v8::script_compiler::CompileOptions::NoCompileOptions,
        v8::script_compiler::NoCacheReason::NoReason,
    ) {
        rv.set(func.into());
    }
}
