import {describe, expect, it, onTestFinished, vi} from "vitest";
import {sleep} from "../../src/util/sleep";

describe(sleep, () => {
    function setup(): void {
        onTestFinished(() => {
            vi.useRealTimers();
        });
    }

    it("resolves after the time", async () => {
        setup();
        vi.useFakeTimers();
        const done = vi.fn();
        sleep(100).then(done);

        await vi.advanceTimersByTimeAsync(99);
        expect(done).not.toHaveBeenCalled();
        await vi.advanceTimersByTimeAsync(1);
        expect(done).toHaveBeenCalledTimes(1);
    });
});
