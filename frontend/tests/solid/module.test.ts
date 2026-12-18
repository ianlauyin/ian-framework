import {flush} from "solid-js";
import {describe, expect, it} from "vitest";
import {PageController, readModuleState, registerStateModule, StateModule} from "../../src";

class CounterModule extends StateModule<{count: number}, "counter"> {
    readonly events: string[] = [];

    constructor() {
        super({count: 0});
    }

    add(): void {
        this.setState(state => {
            state.count += 1;
        });
    }

    override onRegister(): Promise<void> {
        this.events.push("init");
        return Promise.resolve();
    }

    readsItself(): false {
        const modules = this.modules;
        const readsItself: "counter" extends keyof typeof modules ? true : false = false;
        return readsItself;
    }
}

class NamedReaderModule extends StateModule<object, "counter"> {
    constructor() {
        super({});
    }

    get count(): number {
        return 0;
    }
}

class ReaderModule extends StateModule<object, "toString"> {
    constructor() {
        super({});
    }

    get count(): number {
        return this.modules.counter.state.count;
    }
}

declare module "../../src" {
    interface StateModuleRegistry {
        counter: CounterModule;
        toString: ReaderModule;
    }
}

class CounterPage extends PageController<object> {
    protected readonly logName = "counter";

    constructor() {
        super({});
    }

    get count(): number {
        return readModuleState("counter").count;
    }

    add(): void {
        this.modules.counter.add();
    }

    readsState(): false {
        const module = this.modules.counter;
        const readsState: "state" | "onRegister" | "events" | "readsItself" extends Exclude<"state" | "onRegister" | "events" | "readsItself", keyof typeof module> ? false : true = false;
        return readsState;
    }
}

const counter = new CounterModule();

describe(StateModule, () => {
    it("throws when the page calls a module that is not registered", () => {
        const page = new CounterPage();
        expect(() => page.add()).toThrow();
    });

    it("throws when a reader gets the state of a module that is not registered", () => {
        expect(() => readModuleState("counter")).toThrow();
    });

    it("calls onRegister when the module is registered", () => {
        registerStateModule("counter", counter);
        expect(counter.events).toStrictEqual(["init"]);
    });

    it("throws when a name is registered again", () => {
        expect(() => registerStateModule("counter", new CounterModule())).toThrow();
    });

    it("does not give a module to itself", () => {
        expect(counter.readsItself()).toBe(false);
    });

    it("does not take a module under the name of a different module", () => {
        const takes: NamedReaderModule extends Parameters<typeof registerStateModule<"toString">>[1] ? true : false = false;
        expect(takes).toBe(false);
    });

    it("registers a module whose name is an object prototype property", () => {
        expect(() => registerStateModule("toString", new ReaderModule())).not.toThrow();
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
        const state = readModuleState("counter");
        const hasAction: "add" extends keyof typeof state ? true : false = false;
        expect(hasAction).toBe(false);

        const count = state.count;
        counter.add();
        flush();
        expect(readModuleState("counter").count).toBe(count + 1);
    });
});
