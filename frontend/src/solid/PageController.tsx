import {type Params, useInRouter, useParams} from "@solidjs/router";
import {type Accessor, type Context, createContext, createEffect, createSignal, createStore, type Setter, type Store, type StoreSetter, useContext} from "solid-js";
import {BrowserLogger} from "../logger/logger";
import {type ModuleActions, registeredModules} from "./module";
import type {JSX} from "@solidjs/web";

type AnyFunction = (...args: any[]) => any;
type Action = (...args: any[]) => void | Promise<void>;
type PageMemberKeys<P> = Exclude<keyof P, "actions" | "providePageContext" | "state" | "loading">;
type PageReadMembers<P> = {[K in PageMemberKeys<P> as P[K] extends AnyFunction ? never : K]: P[K]};
type PageStore<P> = P extends {readonly state: infer State} ? State : never;

export type PageActions<P> = {[K in PageMemberKeys<P> as P[K] extends Action ? K : never]: P[K]};

export type PageState<P> = PageStore<P> & PageReadMembers<P>;

export interface PageBinding<P extends PageController<any>> {
    readonly state: PageState<P>;
    readonly loading: boolean;
    readonly actions: PageActions<P>;
    readonly providePageContext: (children: () => JSX.Element) => JSX.Element;
}

export function createPageBinding<P extends PageController<any>>(page: P): PageBinding<P> {
    return {
        state: createPageStateView(page),
        providePageContext: page.providePageContext,
        get loading(): boolean {
            return page.loading;
        },
        get actions(): PageActions<P> {
            return page.actions;
        },
    };
}

export abstract class PageController<State extends object> {
    protected abstract readonly logName: string;
    protected tickIntervalMs = 60_000;
    readonly state: Store<State>;
    protected readonly setState: StoreSetter<State>;
    private readonly loadingCount: Accessor<number>;
    private readonly setLoadingCount: Setter<number>;
    private readonly context: Context<this> = createContext<this>();

    // biome-ignore lint/complexity/noBannedTypes: Match the state type of createStore.
    constructor(initialState: State extends Function ? never : State) {
        [this.state, this.setState] = createStore<State>(initialState);
        [this.loadingCount, this.setLoadingCount] = createSignal(0);
    }

    protected get modules(): ModuleActions {
        return registeredModules();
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

    get actions(): PageActions<this> {
        return useContext(this.context);
    }

    readonly providePageContext = (children: () => JSX.Element): JSX.Element => {
        const params = useInRouter() ? useParams() : {};
        createEffect(
            () => JSON.stringify(params),
            key => {
                this.logLifecycleHook("onEnter", () => this.onEnter(JSON.parse(key)));
                const id = this.onTick === PageController.prototype.onTick ? undefined : setInterval(() => this.logLifecycleHook("onTick", () => this.onTick()), this.tickIntervalMs);
                return (): void => {
                    clearInterval(id);
                    this.logLifecycleHook("onLeave", () => this.onLeave());
                };
            }
        );
        const Provider = this.context;
        return <Provider value={this}>{children()}</Provider>;
    };

    private logLifecycleHook(hook: string, run: () => void | Promise<void>): void {
        BrowserLogger.logOperation(`${this.logName}.${hook}`, run);
    }
}

function createPageStateView<P extends PageController<any>>(page: P): PageState<P> {
    return new Proxy(page, {
        get(target, key) {
            if (key in target.state) {
                return target.state[key];
            }
            return target[key as keyof P];
        },
    }) as PageState<P>;
}
