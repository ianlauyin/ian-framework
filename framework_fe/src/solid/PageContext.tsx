import {type Params, useInRouter, useParams} from "@solidjs/router";
import {type Accessor, type Context, createContext, createEffect, createSignal, createStore, type Setter, type Store, type StoreSetter, useContext} from "solid-js";
import {Logger} from "../logger/logger";
import {type ModuleActions, moduleMap} from "./Module";
import type {JSX} from "@solidjs/web";

type Fn = (...args: any[]) => any;
type Action = (...args: any[]) => void | Promise<void>;
type Own<P> = Exclude<keyof P, "action" | "provide" | "state" | "loading">;
type PageGetter<P> = {[K in Own<P> as P[K] extends Fn ? never : K]: P[K]};
type PageStore<P> = P extends {readonly state: infer State} ? State : never;

const instances = new WeakMap<object, PageContext<any>>();

export type PageAction<P> = {[K in Own<P> as P[K] extends Action ? K : never]: P[K]};

export type PageState<P> = PageStore<P> & PageGetter<P>;

export interface Page<P extends PageContext<any>> {
    readonly state: PageState<P>;
    readonly loading: boolean;
    readonly action: PageAction<P>;
    readonly provide: (children: () => JSX.Element) => JSX.Element;
}

export function registerPage<P extends PageContext<any>>(page: P): Page<P> {
    const registered: Page<P> = {
        state: pageState(page),
        provide: page.provide,
        get loading(): boolean {
            return page.loading;
        },
        get action(): PageAction<P> {
            return page.action;
        },
    };
    instances.set(registered, page);
    return registered;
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

    // A method of the class has no owner, so it cannot read `action` of the parent page.
    protected parentAction<P extends PageContext<any>>(parent: Page<P>): PageAction<P> {
        return instances.get(parent) as P;
    }

    protected onEnter(_params: Params): void | Promise<void> {}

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
        const params = useInRouter() ? useParams() : {};
        createEffect(
            () => JSON.stringify(params),
            key => {
                this.log("onEnter", () => this.onEnter(JSON.parse(key)));
                const id = this.onTick === PageContext.prototype.onTick ? undefined : setInterval(() => this.log("onTick", () => this.onTick()), this.tickInterval);
                return (): void => {
                    clearInterval(id);
                    this.log("onLeave", () => this.onLeave());
                };
            }
        );
        const Provider = this.context;
        return <Provider value={this}>{children()}</Provider>;
    };

    private log(hook: string, run: () => void | Promise<void>): void {
        Logger.capture(`${this.name}.${hook}`, run);
    }
}

// Reads a store field first, then a getter of the page.
function pageState<P extends PageContext<any>>(page: P): PageState<P> {
    return new Proxy(page, {
        get(target, key) {
            if (key in target.state) {
                return target.state[key];
            }
            return target[key as keyof P];
        },
    }) as PageState<P>;
}
