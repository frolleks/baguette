use crate::utils::insert_to_object;

pub fn register(
    scope: &mut v8::PinScope,
    object: v8::Local<v8::Object>,
    key: &str,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let func = v8::Function::new(scope, callback).unwrap();
    insert_to_object(scope, object, key, func.into());
}
