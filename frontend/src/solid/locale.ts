import {createStore, flush, untrack} from "solid-js";

export type LocaleDictionaries<Locale extends string, Dictionary extends object> = Record<Locale, Dictionary>;

export interface LocaleState<Locale extends string, Dictionary extends object> {
    locale(): Locale;
    dictionary(): Dictionary;
    setLocale(locale: Locale): void;
}

export function createLocale<Locale extends string, Dictionary extends object>(locales: LocaleDictionaries<Locale, Dictionary>, initialLocale: NoInfer<Locale>): LocaleState<Locale, Dictionary> {
    const [current, setCurrent] = createStore({locale: initialLocale});
    return {
        locale: () => current.locale,
        dictionary: () => locales[current.locale],
        setLocale(locale: Locale): void {
            if (!(locale in locales)) {
                return;
            }
            if (locale === untrack(() => current.locale)) {
                return;
            }
            setCurrent(state => {
                state.locale = locale;
            });
            flush();
        },
    };
}
