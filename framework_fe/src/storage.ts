export interface TypedStorage<Schema extends object> {
    get<K extends keyof Schema & string>(key: K): Schema[K] | null;
    set<K extends keyof Schema & string>(key: K, value: Schema[K]): void;
    remove(key: keyof Schema & string): void;
}

export function createStorage<Schema extends object>(prefix: string, area: "local" | "session" = "local"): TypedStorage<Schema> {
    const storage = (): Storage => (area === "local" ? localStorage : sessionStorage);
    return {
        get<K extends keyof Schema & string>(key: K): Schema[K] | null {
            return attempt(() => {
                const text = storage().getItem(`${prefix}:${key}`);
                return text === null ? null : JSON.parse(text);
            }, null);
        },
        set<K extends keyof Schema & string>(key: K, value: Schema[K]): void {
            attempt(() => storage().setItem(`${prefix}:${key}`, JSON.stringify(value)), undefined);
        },
        remove(key: keyof Schema & string): void {
            attempt(() => storage().removeItem(`${prefix}:${key}`), undefined);
        },
    };
}

function attempt<T>(work: () => T, fallback: T): T {
    try {
        return work();
    } catch {
        return fallback;
    }
}
