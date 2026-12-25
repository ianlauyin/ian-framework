import type {PageContext} from "../page-context";

type AsyncAction = (...args: any[]) => Promise<void>;
type WithLoading = <T>(work: () => Promise<T>) => Promise<T>;

export function Loading<P extends PageContext<any>, M extends AsyncAction>(_page: P, _key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function loaded(this: {withLoading: WithLoading}, ...args: Parameters<M>) {
        return this.withLoading(() => method.apply(this, args));
    } as M;
}
