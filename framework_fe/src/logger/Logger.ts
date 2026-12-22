import {ApiError} from "../http/network";
import {buildEvent, type EventInput, toError} from "./event";
import {Mask} from "./Mask";
import {Queue} from "./Queue";
import {watchNavigation} from "./watchNavigation";
import {watchWindowError} from "./watchWindowError";
import type {LogFields, LoggerOptions} from "./types";

export class Logger {
    private static readonly DEFAULT_SEND_INTERVAL = 60_000;
    private static readonly MIN_SEND_INTERVAL = 1_000;
    private static readonly QUEUE = new Queue();

    private static isInitialized = false;
    private static mask = new Mask([]);
    private static context: LogFields = {};
    private static isTracking = false;

    static init(options: LoggerOptions): void {
        if (Logger.isInitialized) {
            throw new Error("Logger.init() is called twice");
        }
        const sendInterval = options.sendInterval ?? Logger.DEFAULT_SEND_INTERVAL;
        if (!(sendInterval >= Logger.MIN_SEND_INTERVAL)) {
            throw new Error(`Logger sendInterval must be ${Logger.MIN_SEND_INTERVAL} or more`);
        }
        Logger.isInitialized = true;
        Logger.mask = new Mask(options.maskPatterns);
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "hidden") {
                Logger.QUEUE.send();
            }
        });
        window.addEventListener("pagehide", () => Logger.QUEUE.send());
        watchWindowError((action, error) => Logger.error(action, error));
        setInterval(() => Logger.QUEUE.sendWithRetry(), sendInterval);
    }

    static trackNavigation(): void {
        if (Logger.isTracking) {
            return;
        }
        Logger.isTracking = true;
        watchNavigation(url => Logger.addContext("requestUrl", Logger.mask.url(url)));
    }

    static addContext(key: string, value: string | number | boolean): void {
        Logger.context = {...Logger.context, [key]: value};
    }

    static removeContext(...keys: string[]): void {
        Logger.context = Object.fromEntries(Object.entries(Logger.context).filter(([key]) => !keys.includes(key)));
    }

    static stringify(values: unknown[]): string {
        return Logger.mask.json(values);
    }

    static info(action: string, extra: LogFields = {}): void {
        Logger.record({action, level: "info", extra});
    }

    static warn(action: string, error?: Error, extra: LogFields = {}): void {
        Logger.record({action, level: "warn", error, extra});
    }

    static error(action: string, error: Error, extra: LogFields = {}): void {
        Logger.record({action, level: "error", error, extra});
    }

    static async capture<T>(actionName: string, work: (extra: LogFields) => T): Promise<Awaited<T>> {
        const start = performance.now();
        const extra: LogFields = {};
        const latencyMs = (): number => Math.round(performance.now() - start);
        try {
            const output = await work(extra);
            Logger.record({action: actionName, level: "info", extra, latencyMs: latencyMs()});
            return output;
        } catch (error) {
            if (error instanceof ApiError && error.code >= 400 && error.code < 500) {
                Logger.record({action: actionName, level: "warn", error, extra, latencyMs: latencyMs()});
            } else {
                Logger.record({action: actionName, level: "error", error: toError(error), extra, latencyMs: latencyMs()});
            }
            throw error;
        }
    }

    private static record(input: Omit<EventInput, "context">): void {
        const event = buildEvent(Logger.mask, {...input, context: Logger.context});
        if (import.meta.env.DEV) {
            console.info(event);
        } else {
            Logger.QUEUE.push(event);
        }
    }
}
