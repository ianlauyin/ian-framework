use ian_lint_core::lint::shared_rules::ts::effect_explicit_dependencies;

use crate::support::{COMPONENT, check};

#[test]
fn effect_that_changes_state_in_the_second_function_or_only_reads_passes() {
    let source = "
import {useMain} from \"../module\";
export function Page(props) {
    const main = useMain();
    const [text, setText] = createSignal(\"\");
    const [quoted, setQuoted] = createSignal(null);
    createEffect(() => props.value, value => setText(String(value)));
    createEffect(() => main.state.refreshAt, () => setText(\"\"));
    createEffect(() => console.info(text(), main.state.ready));
    createEffect(() => {
        if (quoted() && !exists(quoted())) setQuoted(null);
    });
    createEffect(() => {
        const timer = setInterval(() => setText(\"\"), 1000);
        onCleanup(() => clearInterval(timer));
    });
    createEffect(() => other.set(1));
    createEffect(() => void load(props.id).then(value => setText(value)));
    createEffect(() => {
        const save = () => setText(props.value);
        button.onclick = save;
    });
}
";
    assert!(check(COMPONENT, effect_explicit_dependencies::diagnose, source).is_empty());
}

#[test]
fn effect_that_changes_state_in_the_first_function_fails() {
    let source = "
import {useMain} from \"../module\";
export function Page(props) {
    const main = useMain();
    const [text, setText] = createSignal(\"\");
    const [values, setValues] = createStore({amount: \"\"});
    createEffect(() => setText(String(props.value)));
    createRenderEffect(() => {
        if (main.state.refreshAt !== null) setText(\"\");
    });
    createEffect(() => batch(() => setValues(\"amount\", \"\")));
    createEffect(() => props.list.forEach(item => setText(item)));
    createEffect(() => subscribe(value => setText(value)));
    createEffect(() => {
        if (text() !== props.value) untrack(() => setText(props.value));
    });
}
";
    let errors = check(COMPONENT, effect_explicit_dependencies::diagnose, source);
    assert_eq!(errors.len(), 6);
    assert!(errors[0].starts_with("7 The first function of the effect calls `setText(...)` and tracks each read, so it can overwrite user input."));
    assert!(errors[0].contains("| Read the values in the first function and set the state in the second function: `createEffect(() => props.value, value => ...)`. If `setText(...)` runs later, "));
    assert!(errors[1].starts_with("8 The first function of the effect calls `setText(...)`"));
    assert!(errors[1].contains("`createRenderEffect(() => props.value, "));
    assert!(errors[2].starts_with("11 The first function of the effect calls `setValues(...)`"));
    assert!(errors[3].starts_with("12 The first function of the effect calls `setText(...)`"));
    assert!(errors[4].starts_with("13 The first function of the effect calls `setText(...)`"));
    assert!(errors[5].starts_with("14 The first function of the effect calls `setText(...)`"));
}

#[test]
fn function_of_the_file_that_changes_no_state_at_once_passes() {
    let source = "
export function Page(props) {
    const [text, setText] = createSignal(\"\");
    const [open, setOpen] = createSignal(false);
    const size = () => clamp(props.size);
    const close = () => setOpen(false);
    const load = async () => setText(await fetchText(props.id));
    async function reload() {
        const value = await fetchText(props.id);
        setText(value);
    }
    const start = () => setTimeout(() => setText(props.value), 100);
    const loop = () => loop();
    createEffect(() => console.info(size()));
    createEffect(() => close());
    createEffect(() => void load());
    createEffect(() => void reload());
    createEffect(() => start());
    createEffect(() => loop());
    createEffect(() => setTimeout(() => save(), 100));
    createEffect(() => props.value, () => save());
    const save = () => setText(props.value);
}
";
    assert!(check(COMPONENT, effect_explicit_dependencies::diagnose, source).is_empty());
}

#[test]
fn function_of_the_file_that_changes_state_fails() {
    let source = "
import {useMain} from \"../module\";
export function Page(props) {
    const main = useMain();
    const [text, setText] = createSignal(\"\");
    const save = () => setText(props.value);
    function refresh() {
        setText(\"\");
    }
    const both = () => {
        save();
    };
    const load = async () => {
        setText(props.value);
        await main.load();
    };
    createEffect(() => save());
    createEffect(() => refresh());
    createEffect(() => both());
    createEffect(() => void load());
    createEffect(save);
}
";
    let errors = check(COMPONENT, effect_explicit_dependencies::diagnose, source);
    assert_eq!(errors.len(), 5);
    assert!(errors[0].starts_with("17 The first function of the effect calls `save() -> setText(...)`"));
    assert!(errors[1].starts_with("18 The first function of the effect calls `refresh() -> setText(...)`"));
    assert!(errors[2].starts_with("19 The first function of the effect calls `both() -> save() -> setText(...)`"));
    assert!(errors[3].starts_with("20 The first function of the effect calls `load() -> setText(...)`"));
    assert!(errors[4].starts_with("21 The first function of the effect calls `setText(...)`"));
}
