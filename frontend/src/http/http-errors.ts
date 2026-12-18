const UNUSABLE_RESPONSE_STATUSES = [0, 502, 504];

export interface HttpErrorBody {
    message: string;
}

export class HttpStatusError extends Error {
    readonly status: number;
    readonly requestUrl: string;

    constructor(status: number, errorBody: HttpErrorBody | null, requestUrl = "") {
        super(typeof errorBody?.message === "string" ? errorBody.message : "Unknown error");
        this.status = status;
        this.requestUrl = requestUrl;
    }
}

export class HttpExchangeError extends Error {
    readonly requestUrl: string;

    constructor(message: string, requestUrl: string) {
        super(message);
        this.requestUrl = requestUrl;
    }
}

export function wrapFetchFailure(error: unknown, requestUrl: string): HttpExchangeError {
    return new HttpExchangeError(error instanceof Error ? error.message : String(error), requestUrl);
}

export function classifyHttpFailure(status: number, body: string, requestUrl: string): HttpStatusError | HttpExchangeError {
    if (UNUSABLE_RESPONSE_STATUSES.includes(status)) {
        return new HttpExchangeError(`HTTP ${status}`, requestUrl);
    }
    return new HttpStatusError(status, parseErrorBody(body), requestUrl);
}

function parseErrorBody(body: string): HttpErrorBody | null {
    try {
        return body ? JSON.parse(body) : null;
    } catch {
        return null;
    }
}
