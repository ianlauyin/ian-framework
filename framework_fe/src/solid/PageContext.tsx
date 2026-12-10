import {type Accessor, type Context, createContext, createSignal, createStore, onSettled, type Setter, type Store, type StoreSetter, useContext} from "solid-js";
import {Logger} from "../logger/logger";
import {type ModuleActions, moduleMap} from "./Module";
import type {JSX} from "@solidjs/web";

type Fn = (...args: any[]) => any;
type Action = (...args: any[]) => void | Promise<void>;
type Own<P> = Exclude<keyof P, "action" | "data" | "provide" | "state" | "loading">;
type PageGetter<P> = {[K in Own<P> as P[K] extends Fn ? never : K]: P[K]};
type PageStore<P> = P extends {readonly state: infer State} ? State : never;

export type PageAction<P> = {[K in Own<P> as P[K] extends Action ? K : never]: P[K]};

export type PageData<P> = PageStore<P> & PageGetter<P>;

export interface Page<P extends PageContext<any>> {
    readonly data: PageData<P>;
    readonly loading: boolean;
    readonly action: PageAction<P>;
    readonly provide: (children: () => JSX.Element) => JSX.Element;
}

export function registerPage<P extends PageContext<any>>(page: P): Page<P> {
    return {
        data: pageData(page),
        provide: page.provide,
        get loading(): boolean {
            return page.loading;
        },
        get action(): PageAction<P> {
            return page.action;
        },
    };
}

export abstract class PageContext<State extends object> {
    protected abstract readonly name: string;
    protected tickInterval = 60_000;
    readonly state: Store<State>;
    protected readonly setState: StoreSetter<State>;
    private readonly loadingCount: Accessor<number>;
    private readonly setLoadingCount: Setter<number>;
    private readonly context: Context<this> = createContext<this>();

    constructor(initialState: State extends Function ? never : State) {
        [this.state, this.setState] = createStore<State>(initialState);
        [this.loadingCount, this.setLoadingCount] = createSignal(0);
    }

    protected get modules(): ModuleActions {
        return moduleMap();
    }

    protected onEnter(): void | Promise<void> {}

    protected onTick(): void | Promise<void> {}

    protected onLeave(): void | Promise<void> {}

    protected async withLoading<T>(work: () => Promise<T>): Promise<T> {
        this.setLoadingCount(count => count + 1);
        try {
            return await work();
        } finally {
            this.setLoadingCount(count => count - 1);
        }
    }

    get loading(): boolean {
        return this.loadingCount() > 0;
    }

    get action(): PageAction<this> {
        return useContext(this.context);
    }

    readonly provide = (children: () => JSX.Element): JSX.Element => {
        onSettled(() => {
            this.log("onEnter", () => this.onEnter());
            const id = this.onTick === PageContext.prototype.onTick ? undefined : setInterval(() => this.log("onTick", () => this.onTick()), this.tickInterval);
            return (): void => {
                clearInterval(id);
                this.log("onLeave", () => this.onLeave());
            };
        });
        const Provider = this.context;
        return <Provider value={this}>{children()}</Provider>;
    };

    private log(hook: string, run: () => void | Promise<void>): void {
        Logger.capture(`${this.name}.${hook}`, run);
    }
}

// Reads a store field first, then a getter of the page.
function pageData<P extends PageContext<any>>(page: P): PageData<P> {
    return new Proxy(page, {
        get(target, key) {
            if (key in target.state) {
                return target.state[key];
            }
            return target[key as keyof P];
        },
    }) as PageData<P>;
}
