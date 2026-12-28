import {flush} from "solid-js";
import {describe, expect, it} from "vitest";
import {Module, moduleState, PageContext, registerModule} from "../../src";

class CounterModule extends Module<{count: number}, "counter"> {
    readonly events: string[] = [];

    override onInit(): Promise<void> {
        this.events.push("init");
        return Promise.resolve();
    }

    protected initialStore(): {count: number} {
        return {count: 0};
    }

    add(): void {
        this.setState(state => {
            state.count += 1;
        });
    }

    readsItself(): false {
        const appModules = this.appModules;
        const readsItself: "counter" extends keyof typeof appModules ? true : false = false;
        return readsItself;
    }
}

class NamedReaderModule extends Module<object, "counter"> {
    protected initialStore(): object {
        return {};
    }

    get count(): number {
        return 0;
    }
}

class ReaderModule extends Module<object, "toString"> {
    protected initialStore(): object {
        return {};
    }

    get count(): number {
        return this.appModules.counter.state.count;
    }
}

declare module "../../src" {
    interface ModuleMap {
        counter: CounterModule;
        toString: ReaderModule;
    }
}

class CounterPage extends PageContext<object> {
    protected readonly name = "counter";

    protected initialState(): object {
        return {};
    }

    get count(): number {
        return moduleState("counter").count;
    }

    add(): void {
        this.appModules.counter.add();
    }

    readsState(): false {
        const module = this.appModules.counter;
        const readsState: "state" | "onInit" | "events" | "readsItself" extends Exclude<"state" | "onInit" | "events" | "readsItself", keyof typeof module> ? false : true = false;
        return readsState;
    }
}

const counter = new CounterModule();

describe(Module, () => {
    it("throws when the page calls a module that is not registered", () => {
        const page = new CounterPage();
        expect(() => page.add()).toThrow();
    });

    it("throws when a reader gets the state of a module that is not registered", () => {
        expect(() => moduleState("counter")).toThrow();
    });

    it("calls onInit when the module is registered", () => {
        registerModule("counter", counter);
        expect(counter.events).toStrictEqual(["init"]);
    });

    it("throws when a name is registered again", () => {
        expect(() => registerModule("counter", new CounterModule())).toThrow();
    });

    it("does not give a module to itself", () => {
        expect(counter.readsItself()).toBe(false);
    });

    it("does not take a module under the name of a different module", () => {
        const takes: NamedReaderModule extends Parameters<typeof registerModule<"toString">>[1] ? true : false = false;
        expect(takes).toBe(false);
    });

    it("registers a module whose name is an object prototype property", () => {
        expect(() => registerModule("toString", new ReaderModule())).not.toThrow();
    });

    it("gives the module to a different module", () => {
        expect(new ReaderModule().count).toBe(0);
    });

    it("gives only the actions of the module to the page", () => {
        expect(new CounterPage().readsState()).toBe(false);
    });

    it("gives the module to the page and shows a write", () => {
        const page = new CounterPage();
        expect(page.count).toBe(0);

        page.add();
        flush();
        expect(page.count).toBe(1);
    });

    it("gives only the state of the module and shows a write", () => {
        const state = moduleState("counter");
        const hasAction: "add" extends keyof typeof state ? true : false = false;
        expect(hasAction).toBe(false);

        const count = state.count;
        counter.add();
        flush();
        expect(moduleState("counter").count).toBe(count + 1);
    });
});
