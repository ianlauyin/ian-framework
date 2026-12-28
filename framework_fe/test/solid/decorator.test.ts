import {flush} from "solid-js";
import {describe, expect, it, vi} from "vitest";
import {Loading, Log, Logger, PageContext} from "../../src";

class DecoratedPage extends PageContext<object> {
    protected readonly name = "decorated";
    seen: boolean[] = [];

    protected initialState(): object {
        return {};
    }

    @Log
    @Loading
    load(isFail: boolean): Promise<void> {
        flush();
        this.seen.push(this.loading);
        return isFail ? Promise.reject(new Error("load failed")) : Promise.resolve();
    }

    @Log
    mark(): void {
        this.seen.push(false);
    }

    @Log
    pick(_id: string, _count: number, _filter: {tags: string[]} | null, _note?: string): void {}
}

describe("page decorators", () => {
    it("logs the action with the page name and sets loading while the action runs", async () => {
        const capture = vi.spyOn(Logger, "capture");
        const page = new DecoratedPage();
        await expect(page.load(false)).resolves.toBeUndefined();
        await expect(page.load(true)).rejects.toThrow("load failed");
        flush();

        expect(capture.mock.calls.map(call => call[0])).toStrictEqual(["decorated/load", "decorated/load"]);
        expect(page.seen).toStrictEqual([true, true]);
        expect(page.loading).toBe(false);
    });

    it("logs a sync action and runs it immediately", () => {
        const capture = vi.spyOn(Logger, "capture");
        const page = new DecoratedPage();

        page.mark();
        expect(page.seen).toStrictEqual([false]);
        expect(capture.mock.calls.at(-1)?.[0]).toBe("decorated/mark");
    });

    it("records the arguments as one JSON text in the extra field", async () => {
        const extras: object[] = [];
        vi.spyOn(Logger, "capture").mockImplementation(async (_action, work) => {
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
