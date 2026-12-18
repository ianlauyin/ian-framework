export type LogLevel = "info" | "warn" | "error";
export type LogFields = Record<string, string | number | boolean>;

export interface ClientLogEvent {
    timestamp: string;
    action: string;
    elapsedMs: number | null;
    level: LogLevel;
    errorMessage: string | null;
    errorName: string | null;
    stack: string | null;
    context: LogFields;
    extra: LogFields;
}

export interface BrowserLoggerOptions {
    maskPatterns: RegExp[];
    sendIntervalMs?: number;
}
