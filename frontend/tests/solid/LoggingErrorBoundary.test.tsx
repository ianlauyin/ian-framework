import {type JSX, render} from "@solidjs/web";
import {describe, expect, it, onTestFinished, vi} from "vitest";

function Boom(): never {
    throw new Error("boom");
}

function sentEvents(): {action: string; errorMessage: string | null}[] {
    const body = fetchLog.mock.calls.at(-1)?.[1].body as string;
    return JSON.parse(body).events as {action: string; errorMessage: string | null}[];
}

let fetchLog: ReturnType<typeof vi.fn>;
let dispose: (() => void) | undefined;

function setup(): void {
    vi.resetModules();
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-10-25T12:00:00Z"));
    fetchLog = vi.fn().mockResolvedValue({status: 204});
    vi.stubGlobal("fetch", fetchLog);
    onTestFinished(() => {
        dispose?.();
        dispose = undefined;
        vi.useRealTimers();
    });
}

describe("LoggingErrorBoundary", () => {
    it("shows the fallback and logs the error", async () => {
        setup();
        const [{LoggingErrorBoundary}, {BrowserLogger}] = await Promise.all([import("../../src/solid/LoggingErrorBoundary"), import("../../src/logger/logger")]);
        BrowserLogger.init({maskPatterns: []});
        const root = document.createElement("div");
        let props: {reset: () => void} | undefined;
        dispose = render(
            () => (
                <LoggingErrorBoundary
                    fallback={(received: {reset: () => void}): JSX.Element => {
                        props = received;
                        return <p>fallback text</p>;
                    }}
                >
                    <Boom />
                </LoggingErrorBoundary>
            ),
            root
        );

        expect(root.textContent).toContain("fallback text");
        expect(typeof props?.reset).toBe("function");

        await vi.advanceTimersByTimeAsync(60_000);
        const events = sentEvents();
        const logged = events.find(event => event.action === "ERROR-BOUNDARY/caughtError");
        expect(logged?.errorMessage).toContain("boom");
    });

    it("shows the children again after reset", async () => {
        setup();
        const {LoggingErrorBoundary} = await import("../../src/solid/LoggingErrorBoundary");
        const root = document.createElement("div");
        let isBroken = true;
        let reset = (): void => undefined;
        const Content = (): JSX.Element => {
            if (isBroken) {
                throw new Error("boom");
            }
            return <p>content text</p>;
        };
        dispose = render(
            () => (
                <LoggingErrorBoundary
                    fallback={(props: {reset: () => void}): JSX.Element => {
                        reset = props.reset;
                        return <p>fallback text</p>;
                    }}
                >
                    <Content />
                </LoggingErrorBoundary>
            ),
            root
        );
        expect(root.textContent).toContain("fallback text");

        isBroken = false;
        reset();
        await vi.advanceTimersByTimeAsync(0);
        expect(root.textContent).toContain("content text");
        expect(root.textContent).not.toContain("fallback text");
    });
});
