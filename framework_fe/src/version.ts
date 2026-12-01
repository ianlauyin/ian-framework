const VERSION_URL = "/version";

let currentVersion: string | null = null;
let isInitialized = false;
let onUpdated: (() => void) | undefined;

export interface VersionCheckerOptions {
    onUpdated: () => void;
    checkInterval?: number;
}

export const VersionChecker = {
    init(options: VersionCheckerOptions): void {
        if (isInitialized) {
            throw new Error("VersionChecker.init() is called twice");
        }
        isInitialized = true;
        onUpdated = options.onUpdated;

        check();
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "visible") {
                check();
            }
        });
        if (options.checkInterval !== undefined) {
            setInterval(() => check(), options.checkInterval);
        }
    },

    async reload(): Promise<void> {
        await fetch(window.location.href, {cache: "reload"}).catch(() => undefined);
        window.location.reload();
    },
};

function check(): Promise<void> {
    return readVersion()
        .then(applyVersion)
        .catch(() => undefined);
}

async function readVersion(): Promise<string | null> {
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

function applyVersion(version: string | null): void {
    if (version === null || version === currentVersion) {
        return;
    }
    if (currentVersion === null) {
        currentVersion = version;
        return;
    }
    onUpdated?.();
}
