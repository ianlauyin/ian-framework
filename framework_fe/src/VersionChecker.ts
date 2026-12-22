export interface VersionCheckerOptions {
    onUpdated: () => void;
    checkInterval?: number;
}

export class VersionChecker {
    private static readonly VERSION_URL = "/version";

    private static currentVersion: string | null = null;
    private static isInitialized = false;
    private static onUpdated: (() => void) | undefined;

    static init(options: VersionCheckerOptions): void {
        if (VersionChecker.isInitialized) {
            throw new Error("VersionChecker.init() is called twice");
        }
        VersionChecker.isInitialized = true;
        VersionChecker.onUpdated = options.onUpdated;

        VersionChecker.check();
        document.addEventListener("visibilitychange", () => {
            if (document.visibilityState === "visible") {
                VersionChecker.check();
            }
        });
        if (options.checkInterval !== undefined) {
            setInterval(() => VersionChecker.check(), options.checkInterval);
        }
    }

    static async reload(): Promise<void> {
        await fetch(window.location.href, {cache: "reload"}).catch(() => undefined);
        window.location.reload();
    }

    private static check(): Promise<void> {
        return VersionChecker.readVersion()
            .then(VersionChecker.applyVersion)
            .catch(() => undefined);
    }

    private static async readVersion(): Promise<string | null> {
        const response = await fetch(VersionChecker.VERSION_URL, {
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

    private static applyVersion(version: string | null): void {
        if (version === null || version === VersionChecker.currentVersion) {
            return;
        }
        if (VersionChecker.currentVersion === null) {
            VersionChecker.currentVersion = version;
            return;
        }
        VersionChecker.onUpdated?.();
    }
}
