use ian_lint::fe_structure::root_tag_sync;
use ian_lint_core::lint::rule::StructureDiagnose;

use crate::support::FOOTER;
use crate::support::check_css;
use crate::support::check_sources;

/// The errors for the `index.css` at `path` and an `index.tsx` that imports it.
fn check(path: &str, rule: StructureDiagnose, css: &str, tsx: Option<&str>) -> Vec<String> {
    // The import is on the first line of `tsx`, so that each line keeps its number.
    let tsx = tsx.map(|tsx| format!("import \"./index.css\"; {tsx}"));
    check_css(path, rule, css, tsx.as_deref())
}

/// An `index.tsx` whose exported component returns `jsx`.
fn footer(jsx: &str) -> String {
    format!("export function Footer(props: Props): JSX.Element {{\n    return {jsx};\n}}")
}

#[test]
fn root_selector_is_the_name_of_the_root_tag() {
    let rule = root_tag_sync::diagnose;
    let css = ".main-footer { color: red; }";
    let errors = |tsx: &str| check(FOOTER, rule, css, Some(tsx));

    assert!(errors(&footer(r#"<div class="main-footer wide" />"#)).is_empty());
    assert!(errors(&footer("<div class={`main-footer ${props.class}`} />")).is_empty());
    assert!(errors(&footer(r#"<Modal class="main-footer" />"#)).is_empty());
    assert!(errors(&footer(r#"<div class={["main-footer", props.class, {open: props.open}]} />"#)).is_empty());
    // A wrapper has no name.
    assert!(errors(&footer(r#"<Show when={props.open}><div class="main-footer" /></Show>"#)).is_empty());
    // An `id` that is not a string is data, not a name.
    assert!(errors(&footer(r#"<Page id={props.id}><div class="main-footer" /></Page>"#)).is_empty());
    assert!(errors(&footer(r#"<div id={props.id} class="main-footer" />"#)).is_empty());
    // A string `const` of the file is a name.
    assert!(errors(&format!("const NAME = \"main-footer\";\n{}", footer("<Form class={NAME} />"))).is_empty());
    // A tag in a function before the `return` is not the root tag.
    assert!(errors("export function Footer(): JSX.Element {\n    const row = () => <span class=\"row\" />;\n    return <div class=\"main-footer\">{row()}</div>;\n}").is_empty());
    assert!(errors("const NAME = 1;").is_empty());
    // A tag in an attribute of a wrapper can be the root tag.
    assert!(errors(&footer(r#"<Overlay id={props.id} actions={<div class="main-footer" />}>{props.children}</Overlay>"#)).is_empty());
    assert!(errors(&footer("<div\n        class={`\n            main-footer\n            ${props.class}\n        `}\n    />")).is_empty());

    let different_name = errors(&footer(r#"<div class="main-header" />"#));
    assert_eq!(different_name.len(), 1);
    assert!(different_name[0].contains("The root selector is `.main-footer`, but the root tag, at line 2 of `index.tsx`, is `.main-header`."));

    let inner_tag = errors(&footer(r#"<div class="wide main-footer"><div class="main-footer" /></div>"#));
    assert_eq!(inner_tag.len(), 1);
    assert!(inner_tag[0].contains("is `.wide`"));

    let no_tag = errors(&footer("<Show when={props.open}><Body /></Show>"));
    assert_eq!(no_tag.len(), 1);
    assert!(no_tag[0].contains("returns no tag with an `id` or a `class`"));

    for class in [
        "{className()}",
        "{`${props.class} main-footer`}",
        "{`main-${props.kind}`}",
        "{props.class ? `main-footer ${props.class}` : \"main-footer\"}",
    ] {
        let no_name = errors(&footer(&format!("<div class={class} />")));
        assert_eq!(no_name.len(), 1, "{class}");
        assert!(no_name[0].contains("does not start with a class name"), "{class}");
    }
}

#[test]
fn tag_of_a_component_of_the_file_is_the_root_tag_of_that_component() {
    let rule = root_tag_sync::diagnose;
    let css = ".main-footer { color: red; }";
    let content = |class: &str| {
        format!(
            "{}\nfunction Content(): JSX.Element {{\n    return <div class=\"{class}\" />;\n}}",
            footer("<MainProvider><Content /></MainProvider>")
        )
    };

    assert!(check(FOOTER, rule, css, Some(&content("main-footer"))).is_empty());

    let errors = check(FOOTER, rule, css, Some(&content("main-header")));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("the root tag, at line 5 of `index.tsx`, is `.main-header`"));

    // A component that renders itself.
    let recursive = "export function Footer(): JSX.Element {\n    return <Show when={more()}><Footer /></Show>;\n}";
    assert_eq!(check(FOOTER, rule, css, Some(recursive)).len(), 1);
    let two_recursive = format!(
        "{}\nfunction Content(): JSX.Element {{\n    return <Footer />;\n}}",
        footer("<Show when={props.open}><Content /></Show>")
    );
    assert_eq!(check(FOOTER, rule, css, Some(&two_recursive)).len(), 1);
}

#[test]
fn root_selector_is_an_id_or_a_class_name() {
    let rule = root_tag_sync::diagnose;
    let footer_tsx = footer(r#"<div class="main-footer" />"#);
    let errors = check(FOOTER, rule, "footer { color: red; }", Some(&footer_tsx));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("is a tag selector, not an id or a class name"));
}

#[test]
fn root_name_has_the_same_kind_in_the_two_files() {
    let rule = root_tag_sync::diagnose;

    let errors = check(FOOTER, rule, "#main-footer { color: red; }", Some(&footer(r#"<div class="main-footer" />"#)));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("The root selector is `#main-footer`, but the root tag, at line 2 of `index.tsx`, is `.main-footer`."));

    assert!(check(FOOTER, rule, "#main-footer { color: red; }", Some(&footer(r#"<div id="main-footer" />"#))).is_empty());
    let constant = format!(
        "const FORM_ID = \"main-footer\";\n{}",
        footer("<Modal footer={<button form={FORM_ID} />}><Form id={FORM_ID} /></Modal>")
    );
    assert!(check(FOOTER, rule, "#main-footer { color: red; }", Some(&constant)).is_empty());
}

#[test]
fn root_tag_with_an_id_has_no_class() {
    let rule = root_tag_sync::diagnose;
    let css = "#main-footer { color: red; }";

    let errors = check(FOOTER, rule, css, Some(&footer(r#"<div id="main-footer" class="wide" />"#)));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("src/component/Footer/index.tsx:2 "));

    assert!(check(FOOTER, rule, css, Some(&footer(r#"<div id="main-footer" classList={{open: true}} />"#))).is_empty());
}

#[test]
fn ignore_comment_does_not_stop_the_rule() {
    let rule = root_tag_sync::diagnose;
    let ignore = "ian-lint-ignore --rule root-tag-sync: an old name";

    let css = format!("/* {ignore} */\n.main-footer {{ color: red; }}");
    assert_eq!(check(FOOTER, rule, &css, Some(&footer(r#"<div class="main-header" />"#))).len(), 1);

    let tsx = format!("export function Footer(): JSX.Element {{\n    // {ignore}\n    return <div id=\"main-footer\" class=\"wide\" />;\n}}");
    assert_eq!(check(FOOTER, rule, "#main-footer { color: red; }", Some(&tsx)).len(), 1);
}

#[test]
fn index_css_has_an_index_tsx() {
    let errors = check(FOOTER, root_tag_sync::diagnose, ".main-footer { color: red; }", None);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("has no `index.tsx` in its folder"));
}

#[test]
fn css_file_that_its_component_imports_passes() {
    let files = [
        ("src/index.css", ""),
        ("src/index.tsx", "import \"./index.css\";\n"),
        ("src/component/Button/index.css", ""),
        ("src/component/Button/index.tsx", "import {Show} from \"solid-js\";\nimport \"./index.css\";\n"),
        ("src/page/login/Main/Form/index.css", ".login-page-form { color: red; }"),
        (
            "src/page/login/Main/Form/index.tsx",
            "import \"./index.css\";\nexport function Form(): JSX.Element {\n    return <form class=\"login-page-form\" />;\n}",
        ),
        ("src/style/tokens.css", ""),
        ("other/extra.css", ""),
    ];
    assert_eq!(check_sources(root_tag_sync::diagnose, &files), Vec::<String>::new());
}

#[test]
fn css_file_with_a_different_name_or_with_no_import_fails() {
    let files = [
        ("src/component/Button/button.css", ""),
        ("src/component/Button/index.tsx", "import \"./button.css\";\n"),
        ("src/component/Card/index.css", ""),
        ("src/component/Card/index.tsx", "import \"../Button/index.css\";\n"),
        ("src/page/login/Main/index.css", ""),
        ("src/page/login/Main/Form.tsx", "import \"./index.css\";\n"),
    ];
    let errors = check_sources(root_tag_sync::diagnose, &files);
    assert_eq!(errors.len(), 3);
    assert!(errors[0].starts_with("src/component/Button/button.css:1 The CSS file does not have the name `index.css`."));
    assert!(errors[1].starts_with("src/component/Card/index.css:1 `index.tsx` in the same folder does not import this CSS file."));
    assert!(errors[2].starts_with("src/page/login/Main/index.css:1 This `index.css` has no `index.tsx` in its folder."));
}

#[test]
fn root_tag_is_checked_in_page() {
    let rule = root_tag_sync::diagnose;
    let path = "src/page/login/Main/Form/index.css";
    let form = footer(r#"<form class="login-page-form" />"#);
    assert!(check(path, rule, ".login-page-form { color: red; }", Some(&form)).is_empty());

    let errors = check(path, rule, "#login-page { color: red; }", Some(&form));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("The root selector is `#login-page`, but the root tag, at line 2 of `index.tsx`, is `.login-page-form`."));
}
