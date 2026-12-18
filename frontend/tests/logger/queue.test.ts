import {describe, expect, it, vi} from "vitest";
import {BrowserLogQueue} from "../../src/logger/queue";
import type {ClientLogEvent} from "../../src/logger/types";

let sendBeacon: ReturnType<typeof vi.fn>;

function event(action: string, note = ""): ClientLogEvent {
    return {
        timestamp: "2026-10-25T20:00:00.000+08:00",
        action,
        elapsedMs: null,
        level: "info",
        errorMessage: null,
        errorName: null,
        stack: null,
        context: {},
        extra: {note},
    };
}

function sentActions(): string[][] {
    return sendBeacon.mock.calls.map(call => JSON.parse(call[1].parts[0]).events.map((sent: Pick<ClientLogEvent, "action">) => sent.action));
}

function setup(): void {
    sendBeacon = vi.fn().mockReturnValue(true);
    vi.stubGlobal("navigator", {sendBeacon});
    vi.stubGlobal(
        "Blob",
        class {
            readonly parts: string[];
            readonly options: {type: string};

            constructor(parts: string[], options: {type: string}) {
                this.parts = parts;
                this.options = options;
            }
        }
    );
}

describe(BrowserLogQueue, () => {
    it("sends nothing when it is empty and sends the events one time", () => {
        setup();
        const queue = new BrowserLogQueue();
        queue.sendWithBeacon();
        expect(sendBeacon).not.toHaveBeenCalled();
        queue.push(event("a"));
        queue.push(event("b"));
        queue.sendWithBeacon();
        queue.sendWithBeacon();
        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(sendBeacon.mock.calls[0][0]).toBe("/log");
        expect(sentActions()).toStrictEqual([["a", "b"]]);
    });

    it("keeps the events after a refused beacon and sends them before the newer events", () => {
        setup();
        const queue = new BrowserLogQueue();
        sendBeacon.mockReturnValueOnce(false);
        queue.push(event("a"));
        queue.sendWithBeacon();
        queue.push(event("b"));
        queue.sendWithBeacon();
        expect(sentActions()).toStrictEqual([["a"], ["a", "b"]]);
    });

    it("splits a large queue and drops an event that is larger than one beacon", () => {
        setup();
        const queue = new BrowserLogQueue();
        queue.push(event("a", "x".repeat(40_000)));
        queue.push(event("too-large", "x".repeat(70_000)));
        queue.push(event("b", "x".repeat(40_000)));
        queue.push(event("c"));
        queue.sendWithBeacon();
        expect(sentActions()).toStrictEqual([["a"], ["b", "c"]]);
    });

    it("drops the oldest event when it holds more than 1,000 events", () => {
        setup();
        const queue = new BrowserLogQueue();
        for (let index = 0; index <= 1000; index += 1) {
            queue.push(event(String(index)));
        }
        queue.sendWithBeacon();
        const actions = sentActions().flat();
        expect(actions).toHaveLength(1000);
        expect(actions[0]).toBe("1");
    });
});
