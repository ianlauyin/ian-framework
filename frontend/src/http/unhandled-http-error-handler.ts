import {HttpExchangeError, HttpStatusError} from "./http-errors";

let isInitialized = false;
let isHandlerRunning = false;

export type UnhandledHttpErrorHandler = (exception: HttpStatusError | HttpExchangeError) => void | Promise<void>;

export function installUnhandledHttpErrorHandler(handler: UnhandledHttpErrorHandler): void {
    if (isInitialized) {
        throw new Error("installUnhandledHttpErrorHandler() is called twice");
    }
    isInitialized = true;

    const handle = async (error: unknown): Promise<void> => {
        if (isHandlerRunning) {
            return;
        }
        if (!(error instanceof HttpStatusError || error instanceof HttpExchangeError)) {
            return;
        }

        isHandlerRunning = true;
        await Promise.resolve(handler(error)).finally(() => {
            isHandlerRunning = false;
        });
    };

    window.addEventListener("error", event => {
        handle(event.error);
    });
    window.addEventListener("unhandledrejection", event => {
        handle(event.reason);
    });
}
