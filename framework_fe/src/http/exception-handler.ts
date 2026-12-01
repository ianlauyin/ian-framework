import {ApiError, NetworkConnectionException} from "./network";

let isInitialized = false;
let isHandlerRunning = false;

export type ExceptionHandler = (exception: ApiError | NetworkConnectionException) => void | Promise<void>;

export function setupExceptionHandler(handler: ExceptionHandler): void {
    if (isInitialized) {
        throw new Error("setupExceptionHandler() is called twice");
    }
    isInitialized = true;

    const handle = async (error: unknown): Promise<void> => {
        if (isHandlerRunning) {
            return;
        }
        if (!(error instanceof ApiError || error instanceof NetworkConnectionException)) {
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
