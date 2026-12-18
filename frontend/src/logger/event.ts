import type {LogRedactor} from "./mask";
import type {ClientLogEvent, LogFields, LogLevel} from "./types";

const UNKNOWN_ERROR = "unknown error";
const MAX_STACK_CHARS = 4096;

export interface BrowserLogEventInput {
    action: string;
    level: LogLevel;
    context: LogFields;
    extra: LogFields;
    error?: Error;
    elapsedMs?: number;
}

export function buildBrowserLogEvent(mask: LogRedactor, input: BrowserLogEventInput): ClientLogEvent {
    const error = input.error;
    return {
        timestamp: new Date().toISOString(),
        action: input.action,
        elapsedMs: input.elapsedMs ?? null,
        level: input.level,
        errorMessage: error === undefined ? null : errorMessage(mask, input.level, error),
        errorName: error === undefined ? null : errorName(error),
        stack: error === undefined ? null : formatStackFrames(mask, error),
        context: {...input.context},
        extra: mask.redactFields(input.extra),
    };
}

export function toError(value: unknown): Error {
    return value instanceof Error ? value : errorWithoutStack(String(value));
}

export function errorWithoutStack(message: string): Error {
    const error = new Error(message);
    error.stack = undefined;
    return error;
}

function errorMessage(mask: LogRedactor, level: LogLevel, error: Error): string {
    if (level === "error" && error.message.trim() === "") {
        return UNKNOWN_ERROR;
    }
    return mask.redactText(error.message);
}

function errorName(error: Error): string | null {
    return error.name === "" || error.name === "Error" ? null : error.name;
}

function formatStackFrames(mask: LogRedactor, error: Error): string | null {
    if (error.stack === undefined) {
        return null;
    }
    const header = `${error.name}: ${error.message}\n`;
    const frames = error.stack.startsWith(header) ? error.stack.slice(header.length) : error.stack;
    if (frames.trim() === "") {
        return null;
    }
    return mask.redactText(frames).slice(0, MAX_STACK_CHARS);
}
