import {ApiError} from "../http/network";
import {buildEvent, type EventInput, toError} from "./event";
import {Mask} from "./mask";
import {watchNavigation} from "./navigation";
import {Queue} from "./queue";
import {watchWindowError} from "./watch";
import type {LogFields, LoggerOptions} from "./types";

const DEFAULT_SEND_INTERVAL = 60_000;
const MIN_SEND_INTERVAL = 1_000;
const queue = new Queue();

let isInitialized = false;
let mask = new Mask([]);
let context: LogFields = {};
let isTracking = false;

export const Logger = {
    init(options: LoggerOptions): void {
        if (isInitialized) {
            throw new Error("Logger.init() is called twice");
        }
        const sendInterval = options.sendInterval ?? DEFAULT_SEND_INTERVAL;
        if (!(sendInterval >= MIN_SEND_INTERVAL)) {
            throw new Error(`Logger sendInterval must be ${MIN_SEND_INTERVAL} or more`);
        }
        isInitialized = true;
        mask = new Mask(options.maskPatterns);
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "hidden") {
                queue.send();
            }
        });
        window.addEventListener("pagehide", () => queue.send());
        watchWindowError((action, error) => Logger.error(action, error));
        setInterval(() => queue.sendWithRetry(), sendInterval);
    },

    trackNavigation(): void {
        if (isTracking) {
            return;
        }
        isTracking = true;
        watchNavigation(url => Logger.addContext("requestUrl", mask.url(url)));
    },

    addContext(key: string, value: string | number | boolean): void {
        context = {...context, [key]: value};
    },

    removeContext(...keys: string[]): void {
        context = Object.fromEntries(Object.entries(context).filter(([key]) => !keys.includes(key)));
    },

    // JSON text of the values for an `extra` field. A nested key that matches a mask pattern has a masked value.
    stringify(values: unknown[]): string {
        return mask.json(values);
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

    async capture<T>(actionName: string, work: (extra: LogFields) => T): Promise<Awaited<T>> {
        const start = performance.now();
        const extra: LogFields = {};
        const latencyMs = (): number => Math.round(performance.now() - start);
        try {
            const output = await work(extra);
            record({action: actionName, level: "info", extra, latencyMs: latencyMs()});
            return output;
        } catch (error) {
            if (error instanceof ApiError && error.code >= 400 && error.code < 500) {
                record({action: actionName, level: "warn", error, extra, latencyMs: latencyMs()});
            } else {
                record({action: actionName, level: "error", error: toError(error), extra, latencyMs: latencyMs()});
            }
            throw error;
        }
    },
};

function record(input: Omit<EventInput, "context">): void {
    const event = buildEvent(mask, {...input, context});
    if (import.meta.env.DEV) {
        console.info(event);
    } else {
        queue.push(event);
    }
}
