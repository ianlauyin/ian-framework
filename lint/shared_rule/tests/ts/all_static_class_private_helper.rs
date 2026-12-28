use ian_lint_shared_rule::ts::all_static_class_private_helper;

use crate::support::UTIL;
use crate::support::check;

#[test]
fn helpers_of_an_all_static_class_are_private_static_members() {
    let correct = "
export class StrategyManager {
    private static readonly LABELS = [\"a\"];

    static list(): string[] {
        return StrategyManager.LABELS.map(label => StrategyManager.pad(label));
    }

    private static pad(value: string): string {
        return value.padStart(2, \"0\");
    }
}

export const LIST = StrategyManager.list();";
    assert!(check(UTIL, all_static_class_private_helper::diagnose, correct).is_empty());

    let other_user = "
const DAY_MS = 86_400_000;

export function tomorrow(time: number): number {
    return time + DAY_MS;
}

export class DateUtil {
    static yesterday(time: number): number {
        return time - DAY_MS;
    }
}";
    assert!(check(UTIL, all_static_class_private_helper::diagnose, other_user).is_empty());

    let not_all_static = "
const DAY_MS = 86_400_000;

export class Clock {
    now(): number {
        return DAY_MS;
    }
}";
    assert!(check(UTIL, all_static_class_private_helper::diagnose, not_all_static).is_empty());

    let source = "
const DAY_MS = 86_400_000;

const pad = (value: number): string => String(value).padStart(2, \"0\");

function digits(value: number): string {
    return pad(value);
}

export class DateUtil {
    static format(time: number): string {
        return digits(time + DAY_MS);
    }
}";
    let list = "
const LABELS = [\"a\"];

function createList(): string[] {
    return LABELS;
}

export class StrategyManager {
    static first(): string {
        return LABELS[0];
    }
}

export const LIST = createList();";
    assert!(check(UTIL, all_static_class_private_helper::diagnose, list).is_empty());

    let errors = check(UTIL, all_static_class_private_helper::diagnose, source);
    assert_eq!(
        errors,
        [
            "2 Only the class `DateUtil` uses the top-level helper `DAY_MS`. | Make it a `private static` member of `DateUtil`, and change each use to `DateUtil.DAY_MS`.",
            "6 Only the class `DateUtil` uses the top-level helper `digits`. | Make it a `private static` member of `DateUtil`, and change each use to `DateUtil.digits`.",
        ]
    );
}

#[test]
fn each_destructured_name_is_a_helper() {
    let source = "
const [MIN, MAX] = [0, 9];
const { floor } = Math;
const { width, height } = { width: 1, height: 2 };

export function area(): number {
    return width * height;
}

export class Range {
    static clamp(value: number): number {
        return floor(Math.min(Math.max(value, MIN), MAX));
    }
}";
    let errors = check(UTIL, all_static_class_private_helper::diagnose, source);
    assert_eq!(
        errors,
        [
            "2 Only the class `Range` uses the top-level helper `MAX`. | Make it a `private static` member of `Range`, and change each use to `Range.MAX`.",
            "2 Only the class `Range` uses the top-level helper `MIN`. | Make it a `private static` member of `Range`, and change each use to `Range.MIN`.",
            "3 Only the class `Range` uses the top-level helper `floor`. | Make it a `private static` member of `Range`, and change each use to `Range.floor`.",
        ]
    );
}

#[test]
fn a_file_outside_src_is_not_checked() {
    let source = "
const DAY_MS = 86_400_000;

export class DateUtil {
    static tomorrow(time: number): number {
        return time + DAY_MS;
    }
}";
    assert!(check("test/a.test.ts", all_static_class_private_helper::diagnose, source).is_empty());
}
