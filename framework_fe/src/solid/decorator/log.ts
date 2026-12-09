import {Logger} from "../../logger/logger";

type AsyncMethod = (...args: any[]) => Promise<unknown>;

export function Log<M extends AsyncMethod>(_page: object, key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function logged(this: {name: string}, ...args: Parameters<M>) {
        return Logger.capture(`${this.name}/${key}`, () => method.apply(this, args));
    } as M;
}
