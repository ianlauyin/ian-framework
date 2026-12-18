import {describe, expect, it, vi} from "vitest";
import {createTheme} from "../../src/solid/theme";

describe(createTheme, () => {
    it("starts with the initial theme", () => {
        const state = createTheme<"light" | "dark">("light");
        expect(state.theme()).toBe("light");
    });

    it("gives the new theme after setTheme", () => {
        const state = createTheme<"light" | "dark">("light");
        state.setTheme("dark");
        expect(state.theme()).toBe("dark");
    });

    it("calls onChange with the new theme only when the theme changes", () => {
        const onChange = vi.fn();
        const state = createTheme<"light" | "dark">("light", onChange);
        state.setTheme("light");
        expect(onChange).not.toHaveBeenCalled();
        state.setTheme("dark");
        expect(onChange).toHaveBeenCalledExactlyOnceWith("dark");
    });
});
