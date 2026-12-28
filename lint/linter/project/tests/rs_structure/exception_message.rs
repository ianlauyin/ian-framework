use ian_lint::rule::rs_structure::exception_message::diagnose;

use crate::support::tree_of;

fn places(files: &[(&str, &str)]) -> Vec<(String, u32)> {
    diagnose(&tree_of(files)).into_iter().map(|item| (item.path.display().to_string(), item.line)).collect()
}

/// The lines of the errors in `src/store.rs` when a handler has `call` in its body.
fn store_lines(call: &str, store: &str) -> Vec<u32> {
    let handler = format!("async fn read() -> Result<(), Exception> {{ {call} }}\n");
    let found = places(&[("src/router/api/file.rs", handler.as_str()), ("src/store.rs", store)]);
    assert!(found.iter().all(|(path, _)| path == "src/store.rs"), "an error is not in `src/store.rs`");
    found.into_iter().map(|(_, line)| line).collect()
}

#[test]
fn a_message_in_a_router_that_is_not_a_constant_fails() {
    let source = "\
fn run() -> Response {
    let other = || exception!(code = error_code::NOT_FOUND, \"not found\");
    exception!(severity = Severity::Warn, code = error_code::NOT_FOUND, format!(\"no {id}\"), source = err);
    exception!(code = CODE, MESSAGE)
}
";
    for path in ["src/router.rs", "src/router/api.rs", "src/router/api/team/member.rs", "src/ops/router/account.rs"] {
        let found = diagnose(&tree_of(&[(path, source)]));
        let at: Vec<_> = found.iter().map(|item| (item.line, item.column)).collect();
        assert_eq!(at, [(2, 61), (3, 73), (4, 29)], "{path}");
        assert_eq!(found[0].rule.id, "exception-message");
        assert_eq!(found[0].problem, "The message of `exception!` is not from `error_message.rs`.");
    }
}

#[test]
fn a_constant_and_an_internal_error_pass() {
    let source = "\
fn run() -> Exception {
    exception!(code = error_code::NOT_FOUND, crate::error_message::NOT_FOUND);
    exception!(severity = Severity::Warn, code = error_code::NOT_FOUND, error_message::NOT_FOUND, source = err);
    exception!(code = error_code::INTERNAL_ERROR, format!(\"no {id}\"));
    exception!(code = INTERNAL_ERROR, \"db down\")
}
";
    assert!(places(&[("src/router/api/client.rs", source)]).is_empty());
}

#[test]
fn the_calls_are_followed_until_there_is_no_new_function() {
    let files = [
        ("src/router/api/file.rs", "async fn read() -> Result<(), Exception> { service::load().await }\n"),
        (
            "src/service.rs",
            "async fn load() -> Result<(), Exception> { store::open()?; load().await }\nfn job() -> Exception { exception!(code = NOT_FOUND, \"job\") }\n",
        ),
        ("src/store/mod.rs", "fn open() -> Result<(), exception::Exception> { Err(exception!(code = NOT_FOUND, \"open\")) }\n"),
        ("tests/store.rs", "fn open() -> Exception { exception!(code = NOT_FOUND, \"open\") }\n"),
    ];
    assert_eq!(places(&files), [("src/store/mod.rs".to_owned(), 1)]);
}

#[test]
fn each_form_of_a_call_reaches_the_function() {
    let store = "\
fn open() -> Exception { exception!(code = NOT_FOUND, \"free\") }
impl Store {
    fn open(&self) -> Exception { exception!(code = NOT_FOUND, \"method\") }
    fn all(&self) -> Result<(), Exception> { Self::open(self) }
}
impl Cache {
    fn open(&self) -> Exception { exception!(code = NOT_FOUND, \"cache\") }
}
trait Reader {
    fn next(&self) -> Exception { exception!(code = NOT_FOUND, \"default\") }
}
";
    for (call, lines) in [
        ("open()", vec![1]),
        ("crate::store::open()", vec![1]),
        ("list.map(open)", vec![1]),
        ("vec![open()]", vec![1]),
        ("Store::open(&store)", vec![3]),
        ("store.all()", vec![3]),
        ("store.open()", vec![3, 7]),
        ("Alias::open(&store)", vec![1, 3, 7]),
        ("reader.next()", vec![10]),
        ("store.open", vec![]),
    ] {
        assert_eq!(store_lines(call, store), lines, "{call}");
    }
}

#[test]
fn a_function_that_does_not_return_exception_stops_the_search() {
    let store = "\
fn note(failed: &mut Option<Exception>) { *failed = Some(exception!(code = NOT_FOUND, \"stored\")); open(); }
fn open() -> Exception { exception!(code = NOT_FOUND, \"open\") }
";
    assert!(store_lines("note(&mut failed)", store).is_empty());
}
