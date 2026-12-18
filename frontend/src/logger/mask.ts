import type {LogFields} from "./types";

const REDACTION_TEXT = "***";

export class LogRedactor {
    private readonly patterns: RegExp[];

    constructor(patterns: RegExp[]) {
        this.patterns = patterns.map(pattern => new RegExp(pattern.source, pattern.flags.includes("g") ? pattern.flags : `${pattern.flags}g`));
    }

    redactText(text: string): string {
        return this.patterns.reduce((masked, pattern) => masked.replace(pattern, REDACTION_TEXT), text);
    }

    redactUrl(url: string): string {
        const start = url.search(/[?#]/u);
        if (start === -1) {
            return this.redactText(url);
        }
        const params = url.slice(start).replace(/([?&#])([^=&#]*)=([^&#]*)/gu, (_, separator: string, key: string, value: string) => {
            if (this.matchesFieldName(key)) {
                return `${separator}${key}=${REDACTION_TEXT}`;
            }
            return `${separator}${this.redactText(key)}=${this.redactText(value)}`;
        });
        return `${this.redactText(url.slice(0, start))}${params}`;
    }

    redactFields(fields: LogFields): LogFields {
        if (this.patterns.length === 0) {
            return {...fields};
        }

        const masked: LogFields = {};
        for (const [key, value] of Object.entries(fields)) {
            if (this.matchesFieldName(key)) {
                masked[key] = REDACTION_TEXT;
            } else if (typeof value === "string") {
                masked[key] = this.redactText(value);
            } else {
                masked[key] = value;
            }
        }
        return masked;
    }

    stringifyRedactedArgs(values: unknown[]): string {
        try {
            return JSON.stringify(values, (key, value: unknown) => (this.matchesFieldName(key) ? REDACTION_TEXT : value));
        } catch (error) {
            return `[failed to stringify: ${String(error)}]`;
        }
    }

    private matchesFieldName(key: string): boolean {
        return this.patterns.some(pattern => key.search(pattern) !== -1);
    }
}
