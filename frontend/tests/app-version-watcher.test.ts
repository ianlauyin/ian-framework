import {describe, expect, it, onTestFinished, vi} from "vitest";

interface FakeDocument {
    visibilityState: DocumentVisibilityState;
    listeners: (() => void)[];
    addEventListener: (type: string, listener: () => void) => void;
}

let fakeDocument: FakeDocument;
let fetchMock: ReturnType<typeof vi.fn>;

function respondWith(version: string): void {
    fetchMock.mockResolvedValueOnce({ok: true, json: async () => ({version})});
}

function showPage(): void {
    fakeDocument.visibilityState = "visible";
    for (const listener of fakeDocument.listeners) {
        listener();
    }
}

async function flush(): Promise<void> {
    await new Promise(resolve => {
        setTimeout(resolve, 0);
    });
}

async function loadChecker(): Promise<typeof import("../src/app-version-watcher").AppVersionWatcher> {
    const {AppVersionWatcher} = await import("../src/app-version-watcher");
    return AppVersionWatcher;
}

function setup(): void {
    vi.resetModules();
    fakeDocument = {
        visibilityState: "visible",
        listeners: [],
        addEventListener(type: string, listener: () => void): void {
            if (type === "visibilitychange") {
                fakeDocument.listeners.push(listener);
            }
        },
    };
    fetchMock = vi.fn();
    vi.stubGlobal("document", fakeDocument);
    vi.stubGlobal("fetch", fetchMock);
    onTestFinished(() => {
        vi.useRealTimers();
    });
}

describe("AppVersionWatcher", () => {
    it("calls the handler when the version changes", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        const handler = vi.fn();

        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: handler});
        await flush();
        expect(fetchMock).toHaveBeenCalledWith("/version", {
            method: "GET",
            credentials: "same-origin",
            cache: "no-store",
        });

        respondWith("a");
        showPage();
        await flush();
        expect(handler).not.toHaveBeenCalled();

        respondWith("b");
        showPage();
        await flush();
        expect(handler).toHaveBeenCalledTimes(1);
    });

    it("calls the handler on each check that gets a new version", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        const handler = vi.fn();

        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: handler});
        await flush();

        for (const version of ["b", "b", "a", "c"]) {
            respondWith(version);
            showPage();
            await flush();
        }
        expect(handler).toHaveBeenCalledTimes(3);
    });

    it("ignores a body that has no version text", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        const handler = vi.fn();

        fetchMock.mockResolvedValueOnce({ok: true, json: async () => ({})});
        AppVersionWatcher.init({onVersionMismatch: handler});
        await flush();
        respondWith("a");
        showPage();
        await flush();
        for (const body of [{}, null, {version: 2}]) {
            fetchMock.mockResolvedValueOnce({ok: true, json: async () => body});
            showPage();
            await flush();
        }
        expect(handler).not.toHaveBeenCalled();

        respondWith("b");
        showPage();
        await flush();
        expect(handler).toHaveBeenCalledTimes(1);
    });

    it("throws when init is called twice", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: vi.fn()});
        expect(() => AppVersionWatcher.init({onVersionMismatch: vi.fn()})).toThrow("called twice");
        await flush();
    });

    it("checks only when the page becomes visible", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: vi.fn()});
        await flush();
        expect(fetchMock).toHaveBeenCalledTimes(1);

        fakeDocument.visibilityState = "hidden";
        for (const listener of fakeDocument.listeners) {
            listener();
        }
        await flush();
        expect(fetchMock).toHaveBeenCalledTimes(1);
    });

    it("ignores failed checks", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        const handler = vi.fn();

        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: handler});
        await flush();

        fetchMock.mockRejectedValueOnce(new Error("offline"));
        showPage();
        await flush();
        fetchMock.mockResolvedValueOnce({ok: false});
        showPage();
        await flush();
        expect(handler).not.toHaveBeenCalled();
    });

    it("checks on the interval when the page is hidden", async () => {
        setup();
        vi.useFakeTimers();
        const AppVersionWatcher = await loadChecker();
        const handler = vi.fn();

        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: handler, checkIntervalMs: 1000});
        await vi.advanceTimersByTimeAsync(0);
        expect(fetchMock).toHaveBeenCalledTimes(1);

        respondWith("b");
        await vi.advanceTimersByTimeAsync(1000);
        expect(fetchMock).toHaveBeenCalledTimes(2);
        expect(handler).toHaveBeenCalledTimes(1);

        fakeDocument.visibilityState = "hidden";
        respondWith("b");
        await vi.advanceTimersByTimeAsync(1000);
        expect(fetchMock).toHaveBeenCalledTimes(3);
    });

    it("does not check on a timer without an interval", async () => {
        setup();
        vi.useFakeTimers();
        const AppVersionWatcher = await loadChecker();

        respondWith("a");
        AppVersionWatcher.init({onVersionMismatch: vi.fn()});
        await vi.advanceTimersByTimeAsync(60_000);
        expect(fetchMock).toHaveBeenCalledTimes(1);
    });

    it("reload bypasses the cache before it reloads", async () => {
        setup();
        const AppVersionWatcher = await loadChecker();
        const reload = vi.fn();
        vi.stubGlobal("window", {location: {href: "/folder?x=1", reload}});

        fetchMock.mockRejectedValueOnce(new Error("offline"));
        await AppVersionWatcher.reload();
        expect(fetchMock).toHaveBeenLastCalledWith("/folder?x=1", {cache: "reload"});
        expect(reload).toHaveBeenCalledTimes(1);
    });
});
