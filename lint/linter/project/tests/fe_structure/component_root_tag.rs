use ian_lint::fe_structure::component_root_tag;

use crate::support::FOOTER;
use crate::support::check_css as check;

/// An `index.tsx` whose exported component returns `jsx`.
fn footer(jsx: &str) -> String {
    format!("export function Footer(props: Props): JSX.Element {{\n    return {jsx};\n}}")
}

#[test]
fn root_selector_is_the_name_of_the_root_tag() {
    let rule = component_root_tag::diagnose;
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
    let rule = component_root_tag::diagnose;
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
    let rule = component_root_tag::diagnose;
    let footer_tsx = footer(r#"<div class="main-footer" />"#);
    for tsx in [None, Some(footer_tsx.as_str())] {
        let errors = check(FOOTER, rule, "footer { color: red; }", tsx);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("is a tag selector, not an id or a class name"));
    }
}

#[test]
fn root_name_has_the_same_kind_in_the_two_files() {
    let rule = component_root_tag::diagnose;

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
    let rule = component_root_tag::diagnose;
    let css = "#main-footer { color: red; }";

    let errors = check(FOOTER, rule, css, Some(&footer(r#"<div id="main-footer" class="wide" />"#)));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("src/component/Footer/index.tsx:2 "));

    assert!(check(FOOTER, rule, css, Some(&footer(r#"<div id="main-footer" classList={{open: true}} />"#))).is_empty());
}

#[test]
fn ignore_comment_does_not_stop_the_rule() {
    let rule = component_root_tag::diagnose;
    let ignore = "ian-lint-ignore --rule component-root-tag: an old name";

    let css = format!("/* {ignore} */\n.main-footer {{ color: red; }}");
    assert_eq!(check(FOOTER, rule, &css, Some(&footer(r#"<div class="main-header" />"#))).len(), 1);

    let tsx = format!("export function Footer(): JSX.Element {{\n    // {ignore}\n    return <div id=\"main-footer\" class=\"wide\" />;\n}}");
    assert_eq!(check(FOOTER, rule, "#main-footer { color: red; }", Some(&tsx)).len(), 1);
}

#[test]
fn index_css_has_an_index_tsx() {
    let errors = check(FOOTER, component_root_tag::diagnose, ".main-footer { color: red; }", None);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("has no `index.tsx` in its folder"));
}
