type AsyncMethod = (...args: any[]) => Promise<unknown>;
type WithLoading = <T>(work: () => Promise<T>) => Promise<T>;

export function Loading<M extends AsyncMethod>(_page: object, _key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function loaded(this: {withLoading: WithLoading}, ...args: Parameters<M>) {
        return this.withLoading(() => method.apply(this, args));
    } as M;
}
