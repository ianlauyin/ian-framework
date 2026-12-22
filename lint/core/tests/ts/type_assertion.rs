use ian_lint_core::lint::shared_rules::ts::type_assertion;

use crate::support::check;

#[test]
fn angle_bracket_type_assertion_fails() {
    let source = "const a = <string>value;\nconst b = value as string;\nconst c = <const>[1];";
    let errors = check("src/util/service.ts", type_assertion::diagnose, source);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with("1 The type assertion uses `<Type>value`."));
    assert!(errors[0].ends_with("| Use `value as Type`."));
    assert!(errors[1].starts_with("3 "));

    assert!(check("src/util/service.ts", type_assertion::diagnose, "const b = value as string;").is_empty());
}
