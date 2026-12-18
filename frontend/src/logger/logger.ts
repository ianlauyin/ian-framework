import {HttpStatusError} from "../http/http-errors";
import {type BrowserLogEventInput, buildBrowserLogEvent, toError} from "./event";
import {LogRedactor} from "./mask";
import {watchNavigation} from "./navigation";
import {BrowserLogQueue} from "./queue";
import {listenForWindowErrors} from "./window-errors";
import type {BrowserLoggerOptions, LogFields} from "./types";

const DEFAULT_SEND_INTERVAL = 60_000;
const MIN_SEND_INTERVAL = 1_000;
const queue = new BrowserLogQueue();

let isInitialized = false;
let mask = new LogRedactor([]);
let context: LogFields = {};
let isTrackingNavigation = false;

export const BrowserLogger = {
    init(options: BrowserLoggerOptions): void {
        if (isInitialized) {
            throw new Error("BrowserLogger.init() is called twice");
        }
        const sendIntervalMs = options.sendIntervalMs ?? DEFAULT_SEND_INTERVAL;
        if (!(sendIntervalMs >= MIN_SEND_INTERVAL)) {
            throw new Error(`BrowserLogger sendIntervalMs must be ${MIN_SEND_INTERVAL} or more`);
        }
        isInitialized = true;
        mask = new LogRedactor(options.maskPatterns);
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "hidden") {
                queue.sendWithBeacon();
            }
        });
        window.addEventListener("pagehide", () => queue.sendWithBeacon());
        listenForWindowErrors((action, error) => BrowserLogger.error(action, error));
        setInterval(() => queue.postQueuedBatches(), sendIntervalMs);
    },

    trackNavigation(): void {
        if (isTrackingNavigation) {
            return;
        }
        isTrackingNavigation = true;
        watchNavigation(url => BrowserLogger.setContextField("requestUrl", mask.redactUrl(url)));
    },

    setContextField(key: string, value: string | number | boolean): void {
        context = {...context, [key]: value};
    },

    removeContext(...keys: string[]): void {
        context = Object.fromEntries(Object.entries(context).filter(([key]) => !keys.includes(key)));
    },

    stringifyRedactedArgs(values: unknown[]): string {
        return mask.stringifyRedactedArgs(values);
    },

    info(action: string, extra: LogFields = {}): void {
        record({action, level: "info", extra});
    },

    warn(action: string, error?: Error, extra: LogFields = {}): void {
        record({action, level: "warn", error, extra});
    },

    error(action: string, error: Error, extra: LogFields = {}): void {
        record({action, level: "error", error, extra});
    },

    async logOperation<T>(actionName: string, work: (extra: LogFields) => T): Promise<Awaited<T>> {
        const start = performance.now();
        const extra: LogFields = {};
        const elapsedMs = (): number => Math.round(performance.now() - start);
        try {
            const output = await work(extra);
            record({action: actionName, level: "info", extra, elapsedMs: elapsedMs()});
            return output;
        } catch (error) {
            if (error instanceof HttpStatusError && error.status >= 400 && error.status < 500) {
                record({action: actionName, level: "warn", error, extra, elapsedMs: elapsedMs()});
            } else {
                record({action: actionName, level: "error", error: toError(error), extra, elapsedMs: elapsedMs()});
            }
            throw error;
        }
    },
};

function record(input: Omit<BrowserLogEventInput, "context">): void {
    const event = buildBrowserLogEvent(mask, {...input, context});
    if (import.meta.env.DEV) {
        console.info(event);
    } else {
        queue.push(event);
    }
}
