import type {ClientLogEvent} from "./types";

const LOG_URL = "/log";
const MAX_BEACON_BYTES = 60_000;
const MAX_BUFFERED_EVENTS = 1000;
const BATCH_OVERHEAD_BYTES: number = '{"events":[]}'.length;

type LogEventPayload = Omit<ClientLogEvent, "timestamp" | "elapsedMs"> & {ts: string; latencyMs: number | null};

export class BrowserLogQueue {
    private events: LogEventPayload[] = [];
    private isSending = false;

    push(event: ClientLogEvent): void {
        const {timestamp, elapsedMs, ...fields} = event;
        this.events.push({ts: timestamp, latencyMs: elapsedMs, ...fields});
        if (this.events.length > MAX_BUFFERED_EVENTS) {
            this.events.shift();
        }
    }

    sendWithBeacon(): void {
        while (this.events.length > 0) {
            const count = this.fittingEventCount();
            if (count === 0) {
                this.events.shift();
                continue;
            }
            const events = this.events.slice(0, count);
            const body = new Blob([JSON.stringify({events})], {type: "application/json"});
            if (!navigator.sendBeacon(LOG_URL, body)) {
                return;
            }
            this.events = this.events.slice(count);
        }
    }

    async postQueuedBatches(): Promise<void> {
        if (this.isSending) {
            return;
        }
        this.isSending = true;
        try {
            while (this.events.length > 0) {
                const count = this.fittingEventCount();
                if (count === 0) {
                    this.events.shift();
                    continue;
                }
                const events = this.events.splice(0, count);
                if (!(await postLogBatch(JSON.stringify({events})))) {
                    this.events = [...events, ...this.events].slice(-MAX_BUFFERED_EVENTS);
                    return;
                }
            }
        } finally {
            this.isSending = false;
        }
    }

    private fittingEventCount(): number {
        const encoder = new TextEncoder();
        let bytes = BATCH_OVERHEAD_BYTES;
        let count = 0;
        for (const event of this.events) {
            bytes += encoder.encode(JSON.stringify(event)).length + 1;
            if (bytes > MAX_BEACON_BYTES) {
                break;
            }
            count += 1;
        }
        return count;
    }
}

async function postLogBatch(body: string): Promise<boolean> {
    try {
        const response = await fetch(LOG_URL, {
            method: "POST",
            headers: {"Content-Type": "application/json"},
            body,
            credentials: "same-origin",
            keepalive: true,
        });
        return response.status !== 429 && response.status < 500;
    } catch {
        return false;
    }
}
