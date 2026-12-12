import {describe, expect, it, onTestFinished, vi} from "vitest";

interface FakeDocument {
    visibilityState: DocumentVisibilityState;
    listeners: (() => void)[];
    addEventListener: (type: string, listener: () => void) => void;
}

let fakeDocument: FakeDocument;
let sendBeacon: ReturnType<typeof vi.fn>;
let fetchLog: ReturnType<typeof vi.fn>;

function hidePage(): void {
    fakeDocument.visibilityState = "hidden";
    for (const listener of fakeDocument.listeners) {
        listener();
    }
}

function sentEvents(call: number): any {
    return JSON.parse(sendBeacon.mock.calls[call][1].parts[0]).events;
}

function fetchedEvents(call: number): any {
    return JSON.parse(fetchLog.mock.calls[call][1].body).events;
}

async function loadLogger(): Promise<typeof import("../../src").Logger> {
    const {Logger} = await import("../../src/logger/logger");
    return Logger;
}

function setup(): void {
    vi.resetModules();
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-10-25T12:00:00Z"));
    fakeDocument = {
        visibilityState: "visible",
        listeners: [],
        addEventListener(type: string, listener: () => void): void {
            if (type === "visibilitychange") {
                fakeDocument.listeners.push(listener);
            }
        },
    };
    sendBeacon = vi.fn().mockReturnValue(true);
    vi.stubGlobal("document", fakeDocument);
    vi.stubGlobal("window", {addEventListener: (): void => undefined});
    vi.stubGlobal("location", {pathname: "/home", href: "https://app.example/home?a=1"});
    fetchLog = vi.fn().mockResolvedValue({status: 204});
    vi.stubGlobal("navigator", {sendBeacon});
    vi.stubGlobal("fetch", fetchLog);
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
    onTestFinished(() => {
        vi.useRealTimers();
    });
}

describe("Logger", () => {
    it("prints each event to the console and sends nothing in a DEV build", async () => {
        setup();
        vi.stubEnv("DEV", true);
        const info = vi.spyOn(console, "info").mockImplementation(() => undefined);
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});

        Logger.info("started", {code: 1});
        Logger.error("boom", new Error("it broke"));
        hidePage();
        await vi.advanceTimersByTimeAsync(60_000);

        expect(info).toHaveBeenCalledTimes(2);
        expect(info).toHaveBeenNthCalledWith(1, expect.objectContaining({action: "started", level: "info", extra: {code: 1}}));
        expect(info).toHaveBeenNthCalledWith(2, expect.objectContaining({action: "boom", level: "error", errorMessage: "it broke"}));
        expect(sendBeacon).not.toHaveBeenCalled();
        expect(fetchLog).not.toHaveBeenCalled();
    });

    it("sends the queued events as one batch on each 1 minute interval", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        Logger.info("started");
        Logger.error("boom", new Error("it broke"), {code: 42});
        await vi.advanceTimersByTimeAsync(59_999);
        expect(fetchLog).not.toHaveBeenCalled();

        await vi.advanceTimersByTimeAsync(1);
        expect(fetchLog).toHaveBeenCalledTimes(1);
        expect(fetchLog.mock.calls[0][0]).toBe("/log");
        expect(fetchLog.mock.calls[0][1]).toMatchObject({method: "POST", headers: {"Content-Type": "application/json"}, credentials: "same-origin", keepalive: true});
        expect(fetchedEvents(0)).toStrictEqual([
            {
                ts: "2026-10-25T12:00:00.000Z",
                action: "started",
                latencyMs: null,
                level: "info",
                errorMessage: null,
                errorName: null,
                stack: null,
                context: {},
                extra: {},
            },
            expect.objectContaining({
                level: "error",
                errorMessage: "it broke",
                action: "boom",
                context: {},
                extra: {code: 42},
            }),
        ]);

        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchLog).toHaveBeenCalledTimes(1);

        Logger.info("later");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchLog).toHaveBeenCalledTimes(2);
        expect(fetchedEvents(1)).toHaveLength(1);
    });

    it("sends on the interval that the options give", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: [], sendInterval: 5000});
        Logger.info("started");
        await vi.advanceTimersByTimeAsync(4999);
        expect(fetchLog).not.toHaveBeenCalled();
        await vi.advanceTimersByTimeAsync(1);
        expect(fetchLog).toHaveBeenCalledTimes(1);
    });

    it("throws and does not start when the interval is less than 1 second", async () => {
        setup();
        const Logger = await loadLogger();
        for (const sendInterval of [999, 0, Number.NaN]) {
            expect(() => Logger.init({maskPatterns: [], sendInterval})).toThrow("sendInterval must be 1000 or more");
        }
        Logger.init({maskPatterns: [], sendInterval: 1000});
    });

    it("sends the queue when the page is hidden", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        Logger.warn("leaving");
        hidePage();
        expect(sendBeacon).toHaveBeenCalledTimes(1);

        await vi.advanceTimersByTimeAsync(60_000);
        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(fetchLog).not.toHaveBeenCalled();
    });

    it("masks the value of a matching extra key and each match in a string value", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: [/^(password|token)$/iu, /secret=\S+/u]});
        Logger.info("login secret=keep", {
            password: "hunter2",
            TOKEN: 1234,
            note: "a secret=x and secret=y",
            code: 7,
        });
        hidePage();
        const [event] = sentEvents(0);
        expect(event.action).toBe("login secret=keep");
        expect(event.extra).toStrictEqual({
            password: "***",
            TOKEN: "***",
            note: "a *** and ***",
            code: 7,
        });
    });

    it("keeps the extra values when no mask pattern is set", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        Logger.info("login", {password: "hunter2"});
        hidePage();
        expect(sentEvents(0)[0].extra).toStrictEqual({password: "hunter2"});
    });

    it("keeps the extra of an event when the caller changes the object later", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        const extra = {step: 1};
        Logger.info("login", extra);
        extra.step = 2;
        hidePage();
        expect(sentEvents(0)[0].extra).toStrictEqual({step: 1});
    });

    it("sends the events again after a failed send, before the newer events", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        fetchLog.mockResolvedValueOnce({status: 502});
        fetchLog.mockResolvedValueOnce({status: 429});
        fetchLog.mockRejectedValueOnce(new TypeError("offline"));
        Logger.info("first");
        await vi.advanceTimersByTimeAsync(180_000);
        Logger.info("second");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchLog).toHaveBeenCalledTimes(4);
        expect(fetchedEvents(3).map((event: {action: string}) => event.action)).toStrictEqual(["first", "second"]);
    });

    it("drops the events that the log route refuses with a status that is not 429 and is less than 500", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        fetchLog.mockResolvedValueOnce({status: 400});
        Logger.info("first");
        await vi.advanceTimersByTimeAsync(60_000);
        Logger.info("second");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchedEvents(1).map((event: {action: string}) => event.action)).toStrictEqual(["second"]);
    });

    it("does not put the events of a send that is in progress in a beacon", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        let finish: (response: {status: number}) => void = () => undefined;
        fetchLog.mockReturnValueOnce(
            new Promise(resolve => {
                finish = resolve;
            })
        );
        Logger.info("first");
        await vi.advanceTimersByTimeAsync(60_000);
        Logger.info("second");
        hidePage();
        expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["second"]);
        finish({status: 502});
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchedEvents(1).map((event: {action: string}) => event.action)).toStrictEqual(["first"]);
    });

    it("sends a large queue in batches that are each below the beacon limit", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        for (let index = 0; index < 30; index += 1) {
            Logger.info(`event-${index}`, {text: "é".repeat(2000)});
        }
        hidePage();

        expect(sendBeacon.mock.calls.length).toBeGreaterThan(1);
        const actions: string[] = [];
        for (const [index, call] of sendBeacon.mock.calls.entries()) {
            expect(new TextEncoder().encode(call[1].parts[0]).length).toBeLessThanOrEqual(60_000);
            actions.push(...sentEvents(index).map((event: {action: string}) => event.action));
        }
        expect(actions).toStrictEqual(Array.from({length: 30}, (_, index) => `event-${index}`));
    });

    it("drops an event that is larger than the beacon limit and sends the other events", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        Logger.info("large", {text: "x".repeat(70_000)});
        Logger.info("small");
        hidePage();

        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["small"]);
    });

    it("drops the oldest events when the queue is full", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        sendBeacon.mockReturnValue(false);
        for (let index = 0; index < 1001; index += 1) {
            Logger.info(`event-${index}`);
        }
        hidePage();
        sendBeacon.mockReturnValue(true);
        hidePage();

        const actions = sendBeacon.mock.calls.slice(1).flatMap((_, index) => sentEvents(index + 1).map((event: {action: string}) => event.action));
        expect(actions).toHaveLength(1000);
        expect(actions[0]).toBe("event-1");
        expect(actions.at(-1)).toBe("event-1000");
    });

    it("throws when init is called twice", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        expect(() => Logger.init({maskPatterns: []})).toThrow("called twice");
    });

    it("sends the queue on pagehide", async () => {
        setup();
        const windowListeners: Record<string, () => void> = {};
        vi.stubGlobal("window", {
            addEventListener(type: string, listener: () => void): void {
                windowListeners[type] = listener;
            },
        });
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        Logger.info("started");
        windowListeners.pagehide();
        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(sentEvents(0)).toHaveLength(1);
        windowListeners.pagehide();
        expect(sendBeacon).toHaveBeenCalledTimes(1);
    });

    it("records a window error and an unhandled rejection as error events", async () => {
        setup();
        const windowListeners: Record<string, (event: unknown) => void> = {};
        vi.stubGlobal("window", {
            addEventListener(type: string, listener: (event: unknown) => void): void {
                windowListeners[type] = listener;
            },
        });
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        windowListeners.error({message: "boom"});
        windowListeners.error({message: ""});
        windowListeners.unhandledrejection({reason: new Error("rejected")});
        windowListeners.unhandledrejection({reason: 42});
        hidePage();
        const sent = sentEvents(0).map((event: {level: string; action: string; errorMessage: string}) => [event.level, event.action, event.errorMessage]);
        expect(sent).toStrictEqual([
            ["error", "WINDOW/error", "boom"],
            ["error", "WINDOW/error", "window error"],
            ["error", "WINDOW/unhandledrejection", "rejected"],
            ["error", "WINDOW/unhandledrejection", "42"],
        ]);
    });

    it("records a failed resource load with the tag and the source", async () => {
        setup();
        const windowListeners: Record<string, (event: unknown) => void> = {};
        class FakeElement {
            tagName = "SCRIPT";
            getAttribute(name: string): "/assets/app.js" | null {
                return name === "src" ? "/assets/app.js" : null;
            }
        }
        vi.stubGlobal("Element", FakeElement);
        vi.stubGlobal("window", {
            addEventListener(type: string, listener: (event: unknown) => void): void {
                windowListeners[type] = listener;
            },
        });
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        windowListeners.error({message: "", target: new FakeElement()});
        hidePage();
        expect(sentEvents(0)[0].errorMessage).toBe("DOM source error: <script> /assets/app.js");
    });

    it("keeps a long window error message out of the action and masks it", async () => {
        setup();
        const windowListeners: Record<string, (event: unknown) => void> = {};
        vi.stubGlobal("window", {
            addEventListener(type: string, listener: (event: unknown) => void): void {
                windowListeners[type] = listener;
            },
        });
        const Logger = await loadLogger();
        Logger.init({maskPatterns: [/secret-\d+/u]});
        windowListeners.error({message: `bad secret-42 ${"x".repeat(5000)}`});
        hidePage();
        const [event] = sentEvents(0);
        expect(event.action).toBe("WINDOW/error");
        expect(event.errorMessage).toContain("bad *** ");
        expect(event.errorMessage).not.toContain("secret-42");
    });

    it("records warn with the error text and masks the call extra", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: [/^token$/u]});
        Logger.warn("slow", new Error("timeout"), {token: "abc", step: 1});
        Logger.warn("odd", new Error("plain"));
        Logger.warn("none");
        hidePage();
        const [first, second, third] = sentEvents(0);
        expect(first).toMatchObject({level: "warn", errorMessage: "timeout"});
        expect(first.extra).toStrictEqual({token: "***", step: 1});
        expect(second.errorMessage).toBe("plain");
        expect(third.errorMessage).toBeNull();
    });

    it("sends a fallback error message when the message is empty", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        const empty = "";
        Logger.error("a", new Error(empty));
        Logger.error("b", new Error(`${empty}   `));
        Logger.error("c", new Error(empty));
        hidePage();
        const events = sentEvents(0);
        expect(events.map((event: {errorMessage: string}) => event.errorMessage)).toStrictEqual(["unknown error", "unknown error", "unknown error"]);
    });

    describe("trackNavigation", () => {
        let popstate: (() => void) | undefined;
        let location: {href: string};

        function go(url: string): void {
            location.href = `https://app.example${url}`;
        }

        function setup2(): void {
            popstate = undefined;
            location = {href: "https://app.example/home?a=1"};
            vi.stubGlobal("window", {
                location,
                history: {
                    pushState: (_data: unknown, _unused: string, url: string) => go(url),
                    replaceState: (_data: unknown, _unused: string, url: string) => go(url),
                },
                addEventListener(type: string, listener: () => void): void {
                    if (type === "popstate") {
                        popstate = listener;
                    }
                },
            });
        }

        function requestUrl(Logger: Awaited<ReturnType<typeof loadLogger>>, call: number): string {
            Logger.info("later");
            hidePage();
            return sentEvents(call)[0].context.requestUrl;
        }

        it("stores the page URL and records no event", async () => {
            setup();
            setup2();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            Logger.trackNavigation();
            window.history.pushState({}, "", "/next");
            Logger.info("later");
            hidePage();

            expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["later"]);
        });

        it("stores the new page URL after pushState, replaceState and popstate", async () => {
            setup();
            setup2();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            Logger.trackNavigation();
            expect(requestUrl(Logger, 0)).toBe("https://app.example/home?a=1");
            window.history.pushState({}, "", "/next");
            expect(requestUrl(Logger, 1)).toBe("https://app.example/next");
            window.history.replaceState({}, "", "/other");
            expect(requestUrl(Logger, 2)).toBe("https://app.example/other");
            go("/home");
            popstate?.();
            expect(requestUrl(Logger, 3)).toBe("https://app.example/home");
        });

        it("masks the value of a secret parameter in the page URL", async () => {
            setup();
            setup2();
            go("/home?token=abc");
            const Logger = await loadLogger();
            Logger.init({maskPatterns: [/token/iu]});
            Logger.trackNavigation();

            expect(requestUrl(Logger, 0)).toBe("https://app.example/home?token=***");
        });

        it("wraps history one time when it is called two times", async () => {
            setup();
            setup2();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            Logger.trackNavigation();
            const pushState = window.history.pushState;
            Logger.trackNavigation();

            expect(window.history.pushState).toBe(pushState);
        });
    });

    describe("capture", () => {
        it("records an info event with the latency and returns the output", async () => {
            setup();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            const pending = Logger.capture("cart/count", async extra => {
                await new Promise(resolve => {
                    setTimeout(resolve, 25);
                });
                extra.count = 7;
                return 7;
            });
            await vi.advanceTimersByTimeAsync(25);

            expect(await pending).toBe(7);
            hidePage();
            const events = sentEvents(0);
            expect(events).toHaveLength(1);
            expect(events[0]).toMatchObject({action: "cart/count", level: "info", latencyMs: 25, errorMessage: null});
            expect(events[0].extra).toStrictEqual({count: 7});
        });

        it("takes a sync work and records its output or its thrown error", async () => {
            setup();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            expect(
                await Logger.capture("sum", extra => {
                    extra.total = 3;
                    return 3;
                })
            ).toBe(3);
            await expect(
                Logger.capture("parse", () => {
                    throw new Error("bad input");
                })
            ).rejects.toThrow("bad input");
            hidePage();
            const events = sentEvents(0);
            expect(events[0]).toMatchObject({action: "sum", level: "info", errorMessage: null});
            expect(events[0].extra).toStrictEqual({total: 3});
            expect(events[1]).toMatchObject({action: "parse", level: "error", errorMessage: "bad input"});
        });

        it("records an error event and rethrows when the work rejects", async () => {
            setup();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            await expect(Logger.capture("save", () => Promise.reject(new Error("denied")))).rejects.toThrow("denied");
            const empty = "";
            await expect(Logger.capture("save", () => Promise.reject(new Error(empty)))).rejects.toThrow();
            const textReason: unknown = "text reason";
            await expect(Logger.capture("save", () => Promise.reject(textReason))).rejects.toBe("text reason");
            hidePage();
            const events = sentEvents(0);
            expect(events.map((event: {level: string; errorMessage: string}) => [event.level, event.errorMessage])).toStrictEqual([
                ["error", "denied"],
                ["error", "unknown error"],
                ["error", "text reason"],
            ]);
        });

        it("records a warn event for a client error and an error event for a server error", async () => {
            setup();
            const Logger = await loadLogger();
            const {ApiError} = await import("../../src/http/network");
            Logger.init({maskPatterns: []});
            const rejected = [new ApiError(400, {message: "login_failed"}), new ApiError(499, null), new ApiError(399, null), new ApiError(500, {message: "internal_error"})];
            for (const error of rejected) {
                await expect(Logger.capture("save", () => Promise.reject(error))).rejects.toBe(error);
            }
            hidePage();
            const events = sentEvents(0);
            expect(events.map((event: {level: string; errorMessage: string}) => [event.level, event.errorMessage])).toStrictEqual([
                ["warn", "login_failed"],
                ["warn", "Unknown error"],
                ["error", "Unknown error"],
                ["error", "internal_error"],
            ]);
        });
    });

    describe("context", () => {
        it("puts the added context in each later event", async () => {
            setup();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            Logger.info("before");
            Logger.addContext("user", "u1");
            Logger.addContext("beta", "on");
            Logger.addContext("user", "u2");
            Logger.info("after");
            hidePage();

            const events = sentEvents(0);
            expect(events[0].context).toStrictEqual({});
            expect(events[1].context).toStrictEqual({user: "u2", beta: "on"});
        });

        it("removes the named keys", async () => {
            setup();
            const Logger = await loadLogger();
            Logger.init({maskPatterns: []});
            Logger.addContext("user", "u1");
            Logger.addContext("beta", "on");
            Logger.removeContext("user", "missing");
            Logger.info("after");
            hidePage();

            expect(sentEvents(0)[0].context).toStrictEqual({beta: "on"});
        });
    });

    it("sends the name and the masked stack of an error, without the header line", async () => {
        setup();
        const Logger = await loadLogger();
        Logger.init({maskPatterns: [/secret-\w+/u]});
        const error = new TypeError("it broke");
        error.stack = "TypeError: it broke\n    at load (app.js:1:2)\n    at secret-abc (app.js:3:4)";
        Logger.error("typed", error);
        const plain = new Error("plain");
        plain.stack = `at only (app.js:5:6)${"x".repeat(5000)}`;
        Logger.warn("plain", plain);
        hidePage();
        const [typed, warned] = sentEvents(0);
        expect(typed.errorName).toBe("TypeError");
        expect(typed.stack).toBe("    at load (app.js:1:2)\n    at *** (app.js:3:4)");
        expect(warned.errorName).toBeNull();
        expect(warned.stack).toHaveLength(4096);
        expect(warned.stack.startsWith("at only (app.js:5:6)")).toBe(true);
    });

    it("sends no stack for a thrown value that is not an Error, and no name or stack without an error", async () => {
        setup();
        const thrownText: unknown = "text";
        const Logger = await loadLogger();
        Logger.init({maskPatterns: []});
        await expect(Logger.capture("work", () => Promise.reject(thrownText))).rejects.toBe("text");
        Logger.warn("no error");
        hidePage();
        const [thrown, warned] = sentEvents(0);
        expect(thrown.errorMessage).toBe("text");
        expect(thrown.errorName).toBeNull();
        expect(thrown.stack).toBeNull();
        expect(warned.errorName).toBeNull();
        expect(warned.stack).toBeNull();
    });
});
