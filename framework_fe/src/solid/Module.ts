import {createStore, type Store, type StoreSetter} from "solid-js";

type ModuleAction<M> = {[K in Exclude<keyof M, "onInit"> as M[K] extends (...args: any[]) => void | Promise<void> ? K : never]: M[K]};

const modules: Partial<ModuleMap> = {};

export interface ModuleMap {}

export type ModuleActions = {[K in keyof ModuleMap]: ModuleAction<ModuleMap[K]>};

export type ModuleState<K extends keyof ModuleMap> = ModuleMap[K] extends {readonly state: infer State} ? State : never;

export function registerModule<K extends keyof ModuleMap>(name: K, module: ModuleMap[K]): void {
    if (Object.hasOwn(modules, name)) {
        throw new Error(`module ${String(name)} is already registered`);
    }
    modules[name] = module;
    (module as Pick<Module<object, keyof ModuleMap>, "onInit">).onInit();
}

export function moduleMap(): ModuleMap {
    return modules as ModuleMap;
}

export function moduleState<K extends keyof ModuleMap>(name: K): ModuleState<K> {
    return (moduleMap()[name] as Pick<Module<object, keyof ModuleMap>, "state">).state as ModuleState<K>;
}

export abstract class Module<State extends object, Name extends keyof ModuleMap> {
    readonly state: Store<State>;
    protected readonly setState: StoreSetter<State>;

    constructor(initialState: State extends Function ? never : State) {
        [this.state, this.setState] = createStore<State>(initialState);
    }

    protected get modules(): Omit<ModuleMap, Name> {
        return moduleMap();
    }

    onInit(): Promise<void> {
        return Promise.resolve();
    }
}
