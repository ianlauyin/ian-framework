import {flush} from "solid-js";
import {describe, expect, it, vi} from "vitest";
import {Loading, Log, Logger, PageContext} from "../../src";

class DecoratedPage extends PageContext<object> {
    protected readonly name = "decorated";
    seen: boolean[] = [];

    constructor() {
        super({});
    }

    @Log
    @Loading
    load(value: number, isFail: boolean): Promise<number> {
        flush();
        this.seen.push(this.loading);
        return isFail ? Promise.reject(new Error("load failed")) : Promise.resolve(value);
    }
}

describe("page decorators", () => {
    it("logs the action with the page name and sets loading while the action runs", async () => {
        const capture = vi.spyOn(Logger, "capture");
        const page = new DecoratedPage();
        await expect(page.load(2, false)).resolves.toBe(2);
        await expect(page.load(2, true)).rejects.toThrow("load failed");
        flush();

        expect(capture.mock.calls.map(call => call[0])).toStrictEqual(["decorated/load", "decorated/load"]);
        expect(page.seen).toStrictEqual([true, true]);
        expect(page.loading).toBe(false);
    });
});
