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

async function loadLogger(): Promise<typeof import("../../src").BrowserLogger> {
    const {BrowserLogger} = await import("../../src/logger/logger");
    return BrowserLogger;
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

describe("BrowserLogger", () => {
    it("prints each event to the console and sends nothing in a DEV build", async () => {
        setup();
        vi.stubEnv("DEV", true);
        const info = vi.spyOn(console, "info").mockImplementation(() => undefined);
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});

        BrowserLogger.info("started", {code: 1});
        BrowserLogger.error("boom", new Error("it broke"));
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        BrowserLogger.info("started");
        BrowserLogger.error("boom", new Error("it broke"), {code: 42});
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

        BrowserLogger.info("later");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchLog).toHaveBeenCalledTimes(2);
        expect(fetchedEvents(1)).toHaveLength(1);
    });

    it("sends on the interval that the options give", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: [], sendIntervalMs: 5000});
        BrowserLogger.info("started");
        await vi.advanceTimersByTimeAsync(4999);
        expect(fetchLog).not.toHaveBeenCalled();
        await vi.advanceTimersByTimeAsync(1);
        expect(fetchLog).toHaveBeenCalledTimes(1);
    });

    it("throws and does not start when the interval is less than 1 second", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        for (const sendIntervalMs of [999, 0, Number.NaN]) {
            expect(() => BrowserLogger.init({maskPatterns: [], sendIntervalMs})).toThrow("sendIntervalMs must be 1000 or more");
        }
        BrowserLogger.init({maskPatterns: [], sendIntervalMs: 1000});
    });

    it("sends the queue when the page is hidden", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        BrowserLogger.warn("leaving");
        hidePage();
        expect(sendBeacon).toHaveBeenCalledTimes(1);

        await vi.advanceTimersByTimeAsync(60_000);
        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(fetchLog).not.toHaveBeenCalled();
    });

    it("masks the value of a matching extra key and each match in a string value", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: [/^(password|token)$/iu, /secret=\S+/u]});
        BrowserLogger.info("login secret=keep", {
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        BrowserLogger.info("login", {password: "hunter2"});
        hidePage();
        expect(sentEvents(0)[0].extra).toStrictEqual({password: "hunter2"});
    });

    it("keeps the extra of an event when the caller changes the object later", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        const extra = {step: 1};
        BrowserLogger.info("login", extra);
        extra.step = 2;
        hidePage();
        expect(sentEvents(0)[0].extra).toStrictEqual({step: 1});
    });

    it("sends the events again after a failed send, before the newer events", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        fetchLog.mockResolvedValueOnce({status: 502});
        fetchLog.mockResolvedValueOnce({status: 429});
        fetchLog.mockRejectedValueOnce(new TypeError("offline"));
        BrowserLogger.info("first");
        await vi.advanceTimersByTimeAsync(180_000);
        BrowserLogger.info("second");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchLog).toHaveBeenCalledTimes(4);
        expect(fetchedEvents(3).map((event: {action: string}) => event.action)).toStrictEqual(["first", "second"]);
    });

    it("drops the events that the log route refuses with a status that is not 429 and is less than 500", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        fetchLog.mockResolvedValueOnce({status: 400});
        BrowserLogger.info("first");
        await vi.advanceTimersByTimeAsync(60_000);
        BrowserLogger.info("second");
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchedEvents(1).map((event: {action: string}) => event.action)).toStrictEqual(["second"]);
    });

    it("does not put the events of a send that is in progress in a beacon", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        let finish: (response: {status: number}) => void = () => undefined;
        fetchLog.mockReturnValueOnce(
            new Promise(resolve => {
                finish = resolve;
            })
        );
        BrowserLogger.info("first");
        await vi.advanceTimersByTimeAsync(60_000);
        BrowserLogger.info("second");
        hidePage();
        expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["second"]);
        finish({status: 502});
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchedEvents(1).map((event: {action: string}) => event.action)).toStrictEqual(["first"]);
    });

    it("sends a large queue in batches that are each below the beacon limit", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        for (let index = 0; index < 30; index += 1) {
            BrowserLogger.info(`event-${index}`, {text: "é".repeat(2000)});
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        BrowserLogger.info("large", {text: "x".repeat(70_000)});
        BrowserLogger.info("small");
        hidePage();

        expect(sendBeacon).toHaveBeenCalledTimes(1);
        expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["small"]);
    });

    it("drops the oldest events when the queue is full", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        sendBeacon.mockReturnValue(false);
        for (let index = 0; index < 1001; index += 1) {
            BrowserLogger.info(`event-${index}`);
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        expect(() => BrowserLogger.init({maskPatterns: []})).toThrow("called twice");
    });

    it("sends the queue on pagehide", async () => {
        setup();
        const windowListeners: Record<string, () => void> = {};
        vi.stubGlobal("window", {
            addEventListener(type: string, listener: () => void): void {
                windowListeners[type] = listener;
            },
        });
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        BrowserLogger.info("started");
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: [/secret-\d+/u]});
        windowListeners.error({message: `bad secret-42 ${"x".repeat(5000)}`});
        hidePage();
        const [event] = sentEvents(0);
        expect(event.action).toBe("WINDOW/error");
        expect(event.errorMessage).toContain("bad *** ");
        expect(event.errorMessage).not.toContain("secret-42");
    });

    it("records warn with the error text and masks the call extra", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: [/^token$/u]});
        BrowserLogger.warn("slow", new Error("timeout"), {token: "abc", step: 1});
        BrowserLogger.warn("odd", new Error("plain"));
        BrowserLogger.warn("none");
        hidePage();
        const [first, second, third] = sentEvents(0);
        expect(first).toMatchObject({level: "warn", errorMessage: "timeout"});
        expect(first.extra).toStrictEqual({token: "***", step: 1});
        expect(second.errorMessage).toBe("plain");
        expect(third.errorMessage).toBeNull();
    });

    it("sends a fallback error message when the message is empty", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        const empty = "";
        BrowserLogger.error("a", new Error(empty));
        BrowserLogger.error("b", new Error(`${empty}   `));
        BrowserLogger.error("c", new Error(empty));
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

        function requestUrl(BrowserLogger: Awaited<ReturnType<typeof loadLogger>>, call: number): string {
            BrowserLogger.info("later");
            hidePage();
            return sentEvents(call)[0].context.requestUrl;
        }

        it("stores the page URL and records no event", async () => {
            setup();
            setup2();
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            BrowserLogger.trackNavigation();
            window.history.pushState({}, "", "/next");
            BrowserLogger.info("later");
            hidePage();

            expect(sentEvents(0).map((event: {action: string}) => event.action)).toStrictEqual(["later"]);
        });

        it("stores the new page URL after pushState, replaceState and popstate", async () => {
            setup();
            setup2();
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            BrowserLogger.trackNavigation();
            expect(requestUrl(BrowserLogger, 0)).toBe("https://app.example/home?a=1");
            window.history.pushState({}, "", "/next");
            expect(requestUrl(BrowserLogger, 1)).toBe("https://app.example/next");
            window.history.replaceState({}, "", "/other");
            expect(requestUrl(BrowserLogger, 2)).toBe("https://app.example/other");
            go("/home");
            popstate?.();
            expect(requestUrl(BrowserLogger, 3)).toBe("https://app.example/home");
        });

        it("masks the value of a secret parameter in the page URL", async () => {
            setup();
            setup2();
            go("/home?token=abc");
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: [/token/iu]});
            BrowserLogger.trackNavigation();

            expect(requestUrl(BrowserLogger, 0)).toBe("https://app.example/home?token=***");
        });

        it("wraps history one time when it is called two times", async () => {
            setup();
            setup2();
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            BrowserLogger.trackNavigation();
            const pushState = window.history.pushState;
            BrowserLogger.trackNavigation();

            expect(window.history.pushState).toBe(pushState);
        });
    });

    describe("logOperation", () => {
        it("records an info event with the latency and returns the output", async () => {
            setup();
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            const pending = BrowserLogger.logOperation("cart/count", async extra => {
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
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            expect(
                await BrowserLogger.logOperation("sum", extra => {
                    extra.total = 3;
                    return 3;
                })
            ).toBe(3);
            await expect(
                BrowserLogger.logOperation("parse", () => {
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
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            await expect(BrowserLogger.logOperation("save", () => Promise.reject(new Error("denied")))).rejects.toThrow("denied");
            const empty = "";
            await expect(BrowserLogger.logOperation("save", () => Promise.reject(new Error(empty)))).rejects.toThrow();
            const textReason: unknown = "text reason";
            await expect(BrowserLogger.logOperation("save", () => Promise.reject(textReason))).rejects.toBe("text reason");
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
            const BrowserLogger = await loadLogger();
            const {HttpStatusError} = await import("../../src/http/http-errors");
            BrowserLogger.init({maskPatterns: []});
            const rejected = [
                new HttpStatusError(400, {message: "login_failed"}),
                new HttpStatusError(499, null),
                new HttpStatusError(399, null),
                new HttpStatusError(500, {message: "internal_error"}),
            ];
            for (const error of rejected) {
                await expect(BrowserLogger.logOperation("save", () => Promise.reject(error))).rejects.toBe(error);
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
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            BrowserLogger.info("before");
            BrowserLogger.setContextField("user", "u1");
            BrowserLogger.setContextField("beta", "on");
            BrowserLogger.setContextField("user", "u2");
            BrowserLogger.info("after");
            hidePage();

            const events = sentEvents(0);
            expect(events[0].context).toStrictEqual({});
            expect(events[1].context).toStrictEqual({user: "u2", beta: "on"});
        });

        it("removes the named keys", async () => {
            setup();
            const BrowserLogger = await loadLogger();
            BrowserLogger.init({maskPatterns: []});
            BrowserLogger.setContextField("user", "u1");
            BrowserLogger.setContextField("beta", "on");
            BrowserLogger.removeContext("user", "missing");
            BrowserLogger.info("after");
            hidePage();

            expect(sentEvents(0)[0].context).toStrictEqual({beta: "on"});
        });
    });

    it("sends the name and the masked stack of an error, without the header line", async () => {
        setup();
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: [/secret-\w+/u]});
        const error = new TypeError("it broke");
        error.stack = "TypeError: it broke\n    at load (app.js:1:2)\n    at secret-abc (app.js:3:4)";
        BrowserLogger.error("typed", error);
        const plain = new Error("plain");
        plain.stack = `at only (app.js:5:6)${"x".repeat(5000)}`;
        BrowserLogger.warn("plain", plain);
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
        const BrowserLogger = await loadLogger();
        BrowserLogger.init({maskPatterns: []});
        await expect(BrowserLogger.logOperation("work", () => Promise.reject(thrownText))).rejects.toBe("text");
        BrowserLogger.warn("no error");
        hidePage();
        const [thrown, warned] = sentEvents(0);
        expect(thrown.errorMessage).toBe("text");
        expect(thrown.errorName).toBeNull();
        expect(thrown.stack).toBeNull();
        expect(warned.errorName).toBeNull();
        expect(warned.stack).toBeNull();
    });
});
