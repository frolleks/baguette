use oxc::{allocator::Allocator, parser::Parser, span::SourceType};
use oxc_codegen::Codegen;

pub fn to_js(source: &str) -> Result<String, String> {
    let allocator = Allocator::default();
    let source_type = SourceType::default().with_script(true);
    let parsed = Parser::new(&allocator, source, source_type).parse();

    if parsed.fatal_error || !parsed.diagnostics.is_empty() {
        let messages: Vec<String> = parsed.diagnostics.iter().map(|d| d.to_string()).collect();
        return Err(messages.join("\n"));
    }

    Ok(Codegen::new().build(&parsed.program).code)
}

pub fn run_js<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    js: &str,
) -> Result<v8::Local<'s, v8::Value>, String> {
    v8::tc_scope!(let tc, scope);
    let code = v8::String::new(tc, js).ok_or("source is too long")?;
    let result = v8::Script::compile(tc, code, None).and_then(|script| script.run(tc));

    match result {
        Some(value) => Ok(value),
        None => Err(match tc.exception() {
            Some(e) => e.to_rust_string_lossy(tc),
            None => "execution was terminated".to_string(),
        }),
    }
}
