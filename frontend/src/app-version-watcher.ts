const VERSION_URL = "/version";

let baselineVersion: string | null = null;
let isInitialized = false;
let onVersionMismatch: (() => void) | undefined;

export interface AppVersionWatcherOptions {
    onVersionMismatch: () => void;
    checkIntervalMs?: number;
}

export const AppVersionWatcher = {
    init(options: AppVersionWatcherOptions): void {
        if (isInitialized) {
            throw new Error("AppVersionWatcher.init() is called twice");
        }
        isInitialized = true;
        onVersionMismatch = options.onVersionMismatch;

        checkServerVersion();
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "visible") {
                checkServerVersion();
            }
        });
        if (options.checkIntervalMs !== undefined) {
            setInterval(() => checkServerVersion(), options.checkIntervalMs);
        }
    },

    async reload(): Promise<void> {
        await fetch(window.location.href, {cache: "reload"}).catch(() => undefined);
        window.location.reload();
    },
};

function checkServerVersion(): Promise<void> {
    return fetchServerVersion()
        .then(compareWithBaseline)
        .catch(() => undefined);
}

async function fetchServerVersion(): Promise<string | null> {
    const response = await fetch(VERSION_URL, {
        method: "GET",
        credentials: "same-origin",
        cache: "no-store",
    });
    if (!response.ok) {
        return null;
    }
    const body: {version?: unknown} | null = await response.json();
    return typeof body?.version === "string" ? body.version : null;
}

function compareWithBaseline(version: string | null): void {
    if (version === null || version === baselineVersion) {
        return;
    }
    if (baselineVersion === null) {
        baselineVersion = version;
        return;
    }
    onVersionMismatch?.();
}
