import {type Params, useInRouter, useParams} from "@solidjs/router";
import {type Accessor, type Context, createContext, createEffect, createSignal, createStore, type Setter, type Store, type StoreSetter, useContext} from "solid-js";
import {Logger} from "../logger/Logger";
import {type ModuleActions, moduleMap} from "./module";
import type {JSX} from "@solidjs/web";

type Fn = (...args: any[]) => any;
type Action = (...args: any[]) => void | Promise<void>;
type Own<P> = Exclude<keyof P, "action" | "provide" | "state" | "loading">;
type PageGetter<P> = {[K in Own<P> as P[K] extends Fn ? never : K]: P[K]};
type PageStore<P> = P extends {readonly state: infer State} ? State : never;

export type PageAction<P> = {[K in Own<P> as P[K] extends Action ? K : never]: P[K]};

export type PageState<P> = PageStore<P> & PageGetter<P>;

export interface Page<P extends PageContext<any>> {
    readonly state: PageState<P>;
    readonly loading: boolean;
    readonly action: PageAction<P>;
    readonly provide: (children: () => JSX.Element) => JSX.Element;
}

export function registerPage<P extends PageContext<any>>(page: P): Page<P> {
    return {
        state: pageState(page),
        provide: children => page.provide(children),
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

    constructor() {
        [this.state, this.setState] = createStore<State>(this.initialState());
        [this.loadingCount, this.setLoadingCount] = createSignal(0);
    }

    /** The constructor calls it before the fields of the extended class have a value. */
    protected abstract initialState(): State extends Function ? never : State;

    protected get appModules(): ModuleActions {
        return moduleMap();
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

    provide(children: () => JSX.Element): JSX.Element {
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
    }

    private log(hook: string, run: () => void | Promise<void>): void {
        Logger.capture(`${this.name}.${hook}`, run);
    }
}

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
