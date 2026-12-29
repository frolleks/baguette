use std::{fs, os::unix::fs::MetadataExt};

use crate::utils;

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

pub fn stat(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = args.get(0).to_rust_string_lossy(scope);

    match fs::metadata(&path) {
        Ok(metadata) => {
            let fields = [
                ("dev", metadata.dev() as f64),
                ("ino", metadata.ino() as f64),
                ("mode", metadata.mode() as f64),
                ("nlink", metadata.nlink() as f64),
                ("uid", metadata.uid() as f64),
                ("gid", metadata.gid() as f64),
                ("size", metadata.size() as f64),
                (
                    "mtimeMs",
                    metadata.mtime() as f64 * 1000.0 + metadata.mtime_nsec() as f64 / 1e6,
                ),
            ];

            let metadata_object = v8::Object::new(scope);

            for (key, value) in fields {
                let value = v8::Number::new(scope, value);
                utils::insert_to_object(scope, metadata_object, key, value.into());
            }

            rv.set(metadata_object.into());
        }
        Err(err) => {
            let message = format!("{err}, open '{path}'");
            let message = v8::String::new(scope, &message).unwrap();
            let error = v8::Exception::error(scope, message);
            scope.throw_exception(error);
        }
    }
}
