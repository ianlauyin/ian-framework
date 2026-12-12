import {Logger} from "../../logger/logger";

type Action = (...args: any[]) => void | Promise<void>;

export function Log<M extends Action>(_page: object, key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function logged(this: {name: string}, ...args: Parameters<M>) {
        return Logger.capture(`${this.name}/${key}`, extra => {
            extra.payload = Logger.stringify(args);
            return method.apply(this, args);
        });
    } as M;
}
