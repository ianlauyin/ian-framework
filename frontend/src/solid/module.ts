import {createStore, type Store, type StoreSetter} from "solid-js";

type ActionMethods<M> = {[K in Exclude<keyof M, "onRegister"> as M[K] extends (...args: any[]) => void | Promise<void> ? K : never]: M[K]};

const moduleInstances: Partial<StateModuleRegistry> = {};

export interface StateModuleRegistry {}

export type ModuleActions = {[K in keyof StateModuleRegistry]: ActionMethods<StateModuleRegistry[K]>};

export type ModuleState<K extends keyof StateModuleRegistry> = StateModuleRegistry[K] extends {readonly state: infer State} ? State : never;

export function registerStateModule<K extends keyof StateModuleRegistry>(name: K, module: StateModuleRegistry[K]): void {
    if (Object.hasOwn(moduleInstances, name)) {
        throw new Error(`module ${String(name)} is already registered`);
    }
    moduleInstances[name] = module;
    (module as Pick<StateModule<object, keyof StateModuleRegistry>, "onRegister">).onRegister();
}

export function registeredModules(): StateModuleRegistry {
    return moduleInstances as StateModuleRegistry;
}

export function readModuleState<K extends keyof StateModuleRegistry>(name: K): ModuleState<K> {
    return (registeredModules()[name] as Pick<StateModule<object, keyof StateModuleRegistry>, "state">).state as ModuleState<K>;
}

export abstract class StateModule<State extends object, Name extends keyof StateModuleRegistry> {
    readonly state: Store<State>;
    protected readonly setState: StoreSetter<State>;

    constructor(initialState: State extends Function ? never : State) {
        [this.state, this.setState] = createStore<State>(initialState);
    }

    protected get modules(): Omit<StateModuleRegistry, Name> {
        return registeredModules();
    }

    onRegister(): Promise<void> {
        return Promise.resolve();
    }
}
