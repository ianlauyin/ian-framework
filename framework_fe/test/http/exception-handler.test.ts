import {describe, expect, it, vi} from "vitest";

let listeners: Record<string, (event: any) => void>;

async function setup(handler: (error: unknown) => void | Promise<void>): Promise<typeof import("../../src/http/network")> {
    const {setupExceptionHandler} = await import("../../src/http/setupExceptionHandler");
    setupExceptionHandler(handler);
    return import("../../src/http/network");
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

describe("setupExceptionHandler", () => {
    it("gives only ApiError and NetworkConnectionException to the handler", async () => {
        stubWindow();
        const handler = vi.fn();
        const {ApiError, NetworkConnectionException} = await setup(handler);
        const apiError = new ApiError(400, {message: "bad"});
        const networkError = new NetworkConnectionException("down", "/api/item");

        const flush = (): Promise<unknown> =>
            new Promise(resolve => {
                setTimeout(resolve, 0);
            });

        listeners.error({error: apiError});
        await flush();
        listeners.unhandledrejection({reason: networkError});
        await flush();
        listeners.error({error: new Error("other")});
        listeners.unhandledrejection({reason: "text"});

        expect(handler.mock.calls).toStrictEqual([[apiError], [networkError]]);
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
        const {ApiError} = await setup(handler);

        listeners.error({error: new ApiError(400, null)});
        listeners.error({error: new ApiError(500, null)});
        expect(handler).toHaveBeenCalledTimes(1);

        finish();
        await Promise.resolve();
        await Promise.resolve();
        listeners.error({error: new ApiError(500, null)});
        expect(handler).toHaveBeenCalledTimes(2);
    });

    it("throws when it is called twice", async () => {
        stubWindow();
        await setup(vi.fn());
        await expect(setup(vi.fn())).rejects.toThrow("called twice");
    });
});
