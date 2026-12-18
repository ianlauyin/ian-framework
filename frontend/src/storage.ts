export interface JsonWebStorage<Schema extends object> {
    get<K extends keyof Schema & string>(key: K): Schema[K] | null;
    set<K extends keyof Schema & string>(key: K, value: Schema[K]): void;
    remove(key: keyof Schema & string): void;
}

export function createJsonWebStorage<Schema extends object>(prefix: string, storageArea: "local" | "session" = "local"): JsonWebStorage<Schema> {
    const storage = (): Storage => (storageArea === "local" ? localStorage : sessionStorage);
    return {
        get<K extends keyof Schema & string>(key: K): Schema[K] | null {
            return tryStorageOperation(() => {
                const text = storage().getItem(`${prefix}:${key}`);
                return text === null ? null : JSON.parse(text);
            }, null);
        },
        set<K extends keyof Schema & string>(key: K, value: Schema[K]): void {
            tryStorageOperation(() => storage().setItem(`${prefix}:${key}`, JSON.stringify(value)), undefined);
        },
        remove(key: keyof Schema & string): void {
            tryStorageOperation(() => storage().removeItem(`${prefix}:${key}`), undefined);
        },
    };
}

function tryStorageOperation<T>(work: () => T, fallback: T): T {
    try {
        return work();
    } catch {
        return fallback;
    }
}
