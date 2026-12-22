use ian_lint_core::lint::shared_rules::ts::round_scale;

use crate::support::{COMPONENT, UTIL, check};

#[test]
fn round_to_a_scale_with_math_fails() {
    assert_eq!(
        check(COMPONENT, round_scale::diagnose, "const a = <em>{(Math.floor(total() * 100) / 100).toFixed(2)}</em>;"),
        [
            "1 `Math.floor(value * 100) / 100` can give a result that is one unit too low. | Round in one function of the project that removes the floating-point error before it rounds, and call that function here."
        ]
    );
    assert_eq!(
        check(UTIL, round_scale::diagnose, "const a = Math.round(total * 100) / 100;"),
        [
            "1 `Math.round(value * 100) / 100` can give a result that is one unit too low. | Round in one function of the project that removes the floating-point error before it rounds, and call that function here."
        ]
    );

    for source in [
        "const odds = Math.floor(((odds * prize) / 2000) * 10000) / 10000;",
        "const a = Math.floor(prize * unit) / unit;",
        "const a = Math.trunc(unit * prize) / (unit);",
        "const a = Math.floor(prize * 10 ** scale) / 10 ** scale;",
    ] {
        assert_eq!(check(UTIL, round_scale::diagnose, source).len(), 1, "{source}");
    }

    for source in [
        "const a = AmountUtil.roundDown(total, 2).toFixed(2);",
        "const a = Math.floor(Math.random() * 100);",
        "const a = Math.floor(Number((value * factor).toFixed(6))) / factor;",
        "const a = Math.floor(Math.round(max * 10000) / 100) / 100;",
        "const a = Math.floor(total * 100) / 1000;",
        "const a = Math.floor(min / step) * step;",
    ] {
        assert!(check(UTIL, round_scale::diagnose, source).is_empty(), "{source}");
    }
}
