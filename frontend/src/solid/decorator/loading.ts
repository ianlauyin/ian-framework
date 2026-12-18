type AsyncAction = (...args: any[]) => Promise<void>;
type WithLoading = <T>(work: () => Promise<T>) => Promise<T>;

export function TrackPageLoading<M extends AsyncAction>(_page: object, _key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function trackActionLoading(this: {withLoading: WithLoading}, ...args: Parameters<M>) {
        return this.withLoading(() => method.apply(this, args));
    } as M;
}
