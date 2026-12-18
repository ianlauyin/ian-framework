import {createStore, flush, untrack} from "solid-js";

export interface ThemeState<Theme extends string> {
    theme(): Theme;
    setTheme(theme: Theme): void;
}

export function createTheme<Theme extends string>(initialTheme: NoInfer<Theme>, onChange?: (theme: Theme) => void): ThemeState<Theme> {
    const [state, setState] = createStore({theme: initialTheme as Theme});
    return {
        theme: () => state.theme,
        setTheme(theme: Theme): void {
            if (theme === untrack(() => state.theme)) {
                return;
            }
            setState(draft => {
                draft.theme = theme;
            });
            flush();
            onChange?.(theme);
        },
    };
}
