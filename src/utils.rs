pub fn insert_to_object(
    scope: &mut v8::PinScope,
    object: v8::Local<v8::Object>,
    key: &str,
    value: v8::Local<v8::Value>,
) {
    let key = v8::String::new(scope, key).unwrap();
    object.set(scope, key.into(), value);
}
