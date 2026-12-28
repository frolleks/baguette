pub fn register(
    scope: &mut v8::PinScope,
    functions: v8::Local<v8::Object>,
    key: &str,
    function: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let key = v8::String::new(scope, key).unwrap();
    let func = v8::Function::new(scope, function).unwrap();

    functions.set(scope, key.into(), func.into());
}
