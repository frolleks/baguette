use swc_common::{SourceMap, errors::Handler, sync::Lrc};
use swc_ts_fast_strip::{Options, operate};

fn strip(source: String, filename: String) -> Result<String, String> {
    let source_map: Lrc<SourceMap> = Default::default();
    // SWC prints detailed syntax errors to stderr through this handler.
    let handler =
        Handler::with_emitter_writer(Box::new(std::io::stderr()), Some(source_map.clone()));

    let options = Options {
        filename: Some(filename),
        ..Default::default()
    };

    operate(&source_map, &handler, source, options)
        .map(|output| output.code)
        .map_err(|err| err.message)
}

pub fn strip_types(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let source = args.get(0).to_rust_string_lossy(scope);
    let filename = args.get(1).to_rust_string_lossy(scope);

    match strip(source, filename.clone()) {
        Ok(code) => {
            let code = v8::String::new(scope, &code).unwrap();
            rv.set(code.into());
        }
        Err(message) => {
            let message = v8::String::new(scope, &format!("{message} ({filename})")).unwrap();
            let error = v8::Exception::syntax_error(scope, message);
            scope.throw_exception(error);
        }
    }
}
