import {flush} from "solid-js";
import {describe, expect, it, vi} from "vitest";
import {BrowserLogger, LogPageAction, PageController, TrackPageLoading} from "../../src";

class DecoratedPage extends PageController<object> {
    protected readonly logName = "decorated";
    seen: boolean[] = [];

    constructor() {
        super({});
    }

    @LogPageAction
    @TrackPageLoading
    load(isFail: boolean): Promise<void> {
        flush();
        this.seen.push(this.loading);
        return isFail ? Promise.reject(new Error("load failed")) : Promise.resolve();
    }

    @LogPageAction
    mark(): void {
        this.seen.push(false);
    }

    @LogPageAction
    pick(_id: string, _count: number, _filter: {tags: string[]} | null, _note?: string): void {}
}

describe("page decorators", () => {
    it("logs the action with the page name and sets loading while the action runs", async () => {
        const logOperation = vi.spyOn(BrowserLogger, "logOperation");
        const page = new DecoratedPage();
        await expect(page.load(false)).resolves.toBeUndefined();
        await expect(page.load(true)).rejects.toThrow("load failed");
        flush();

        expect(logOperation.mock.calls.map(call => call[0])).toStrictEqual(["decorated/load", "decorated/load"]);
        expect(page.seen).toStrictEqual([true, true]);
        expect(page.loading).toBe(false);
    });

    it("logs a sync action and runs it immediately", () => {
        const logOperation = vi.spyOn(BrowserLogger, "logOperation");
        const page = new DecoratedPage();

        page.mark();
        expect(page.seen).toStrictEqual([false]);
        expect(logOperation.mock.calls.at(-1)?.[0]).toBe("decorated/mark");
    });

    it("records the arguments as one JSON text in the extra field", async () => {
        const extras: object[] = [];
        vi.spyOn(BrowserLogger, "logOperation").mockImplementation(async (_action, work) => {
            const extra = {};
            const output = await work(extra);
            extras.push(extra);
            return output;
        });
        const page = new DecoratedPage();

        page.pick("a1", 2, {tags: ["x"]}, undefined);
        page.pick("a2", 0, null);
        page.mark();
        await Promise.resolve();

        expect(extras).toStrictEqual([{payload: '["a1",2,{"tags":["x"]},null]'}, {payload: '["a2",0,null]'}, {payload: "[]"}]);
    });
});
