use ian_lint_core::lint::shared_rules::ts::class_method_order;

use crate::support::UTIL;
use crate::support::check;

const FIX: &str = "Use this order: constructor, override methods, other methods, private methods.";

#[test]
fn methods_in_the_order_pass() {
    let source = "
class A extends B {
    private readonly cache = new Map();
    private constructor() { super(); }
    override save() {}
    override get value() { return 1; }
    load() {}
    static create() {}
    private read() {}
    #write() {}
    override count = 1;
    flush = () => {};
}
class C extends B {
    override save() {}
    load() {}
}";
    assert!(check(UTIL, class_method_order::diagnose, source).is_empty());
}

#[test]
fn a_method_below_a_later_group_fails() {
    for (first, second) in [
        ("override save() {}", "constructor() {}"),
        ("load() {}", "constructor() {}"),
        ("private read() {}", "constructor() {}"),
        ("load() {}", "override save() {}"),
        ("private read() {}", "override save() {}"),
        ("private read() {}", "load() {}"),
        ("#read() {}", "load() {}"),
    ] {
        let source = format!("class A extends B {{\n    {first}\n    {second}\n}}");
        assert_eq!(check(UTIL, class_method_order::diagnose, &source).len(), 1, "{source}");
    }
}

#[test]
fn only_the_first_error_of_each_class_is_shown() {
    let source = "
class A {
    #read() {}
    load() {}
    save() {}
    run() {
        return class extends B {
            load() {}
            override [key]() {}
        };
    }
}";
    let errors = check(UTIL, class_method_order::diagnose, source);
    assert_eq!(
        errors,
        [format!("4 The method `load` is below `#read`. | {FIX}"), format!("9 The method `key` is below `load`. | {FIX}")]
    );
}

#[test]
fn a_file_outside_src_is_not_checked() {
    let source = "class A {\n    private read() {}\n    load() {}\n}";
    assert!(check("test/a.test.ts", class_method_order::diagnose, source).is_empty());
}
