pub fn run_js(scope: &mut v8::ContextScope<v8::HandleScope>, code: String) {
    v8::tc_scope!(let tc, scope);
    let source = v8::String::new(tc, code.as_str()).unwrap();
    let ok = match v8::Script::compile(tc, source, None) {
        Some(script) => script.run(tc).is_some(),
        None => false,
    };

    if !ok {
        if let Some(error) = tc.exception() {
            eprintln!("Uncaught {}", error.to_rust_string_lossy(tc));
        }
        std::process::exit(1);
    }
}
