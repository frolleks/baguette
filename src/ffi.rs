use crate::utils::insert_to_object;

pub fn register(
    scope: &mut v8::PinScope,
    object: v8::Local<v8::Object>,
    key: &str,
    callback: v8::FunctionCallback,
) {
    let func = v8::Function::new_raw(scope, callback).unwrap();

    insert_to_object(scope, object, key, func.into());
}
