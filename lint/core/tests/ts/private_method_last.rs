use ian_lint_core::lint::shared_rules::ts::private_method_last;

use crate::support::{UTIL, check};

#[test]
fn private_methods_are_at_the_bottom_of_the_class() {
    let correct = "
class Service {
    private readonly cache = new Map();

    load() {}

    save() {}

    private read() {}

    #write() {}

    private flush = () => {};
}";
    assert!(check(UTIL, private_method_last::diagnose, correct).is_empty());

    let source = "
class Service {
    private read() {}

    load() {}

    save() {}
}";
    let errors = check(UTIL, private_method_last::diagnose, source);
    assert_eq!(errors, ["5 The method `load` is after the private method `read`. | Move `load` above `read`."]);

    let hash = "class Service {\n    #read() {}\n\n    load() {}\n}";
    assert_eq!(check(UTIL, private_method_last::diagnose, hash).len(), 1);
}
