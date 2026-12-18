import {BrowserLogger} from "../../logger/logger";

type Action = (...args: any[]) => void | Promise<void>;

export function LogPageAction<M extends Action>(_page: object, key: string, descriptor: TypedPropertyDescriptor<M>): void {
    const method = descriptor.value as M;
    descriptor.value = function logPageAction(this: {logName: string}, ...args: Parameters<M>) {
        return BrowserLogger.logOperation(`${this.logName}/${key}`, extra => {
            extra.payload = BrowserLogger.stringifyRedactedArgs(args);
            return method.apply(this, args);
        });
    } as M;
}
