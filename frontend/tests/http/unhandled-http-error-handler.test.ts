import {describe, expect, it, vi} from "vitest";

let listeners: Record<string, (event: any) => void>;

async function setup(handler: (error: unknown) => void | Promise<void>): Promise<typeof import("../../src/http/http-errors")> {
    const {installUnhandledHttpErrorHandler} = await import("../../src/http/unhandled-http-error-handler");
    installUnhandledHttpErrorHandler(handler);
    return import("../../src/http/http-errors");
}

function stubWindow(): void {
    vi.resetModules();
    listeners = {};
    vi.stubGlobal("window", {
        addEventListener(type: string, listener: (event: any) => void): void {
            listeners[type] = listener;
        },
    });
}

describe("installUnhandledHttpErrorHandler", () => {
    it("gives only HttpStatusError and HttpExchangeError to the handler", async () => {
        stubWindow();
        const handler = vi.fn();
        const {HttpStatusError, HttpExchangeError} = await setup(handler);
        const apiError = new HttpStatusError(400, {message: "bad"});
        const wrapFetchFailure = new HttpExchangeError("down", "/api/item");

        const flush = (): Promise<unknown> =>
            new Promise(resolve => {
                setTimeout(resolve, 0);
            });

        listeners.error({error: apiError});
        await flush();
        listeners.unhandledrejection({reason: wrapFetchFailure});
        await flush();
        listeners.error({error: new Error("other")});
        listeners.unhandledrejection({reason: "text"});

        expect(handler.mock.calls).toStrictEqual([[apiError], [wrapFetchFailure]]);
    });

    it("ignores an error while the handler is running", async () => {
        stubWindow();
        let finish = (): void => undefined;
        const handler = vi.fn(
            () =>
                new Promise<void>(resolve => {
                    finish = resolve;
                })
        );
        const {HttpStatusError} = await setup(handler);

        listeners.error({error: new HttpStatusError(400, null)});
        listeners.error({error: new HttpStatusError(500, null)});
        expect(handler).toHaveBeenCalledTimes(1);

        finish();
        await Promise.resolve();
        await Promise.resolve();
        listeners.error({error: new HttpStatusError(500, null)});
        expect(handler).toHaveBeenCalledTimes(2);
    });

    it("throws when it is called twice", async () => {
        stubWindow();
        await setup(vi.fn());
        await expect(setup(vi.fn())).rejects.toThrow("called twice");
    });
});
