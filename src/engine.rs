pub fn run_js(scope: &mut v8::PinScope<'_, '_>, code: &str) -> bool {
    v8::tc_scope!(let tc, scope);

    let source = v8::String::new(tc, code).unwrap();
    let result = v8::Script::compile(tc, source, None).and_then(|script| script.run(tc));

    if result.is_some() {
        return true;
    }

    report_exception(tc);
    false
}

fn report_exception(tc: &mut v8::PinnedRef<'_, v8::TryCatch<v8::HandleScope>>) {
    let text = tc
        .stack_trace()
        .or_else(|| tc.exception())
        .map(|value| value.to_rust_string_lossy(tc))
        .unwrap_or_else(|| "execution terminated".to_string());

    eprintln!("Uncaught {text}");
}
