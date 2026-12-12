import {createRouter, type Params, type RouteSectionProps, useNavigate} from "@solidjs/router";
import {type JSX, render} from "@solidjs/web";
import {flush} from "solid-js";
import {describe, expect, expectTypeOf, it, onTestFinished, vi} from "vitest";
import {Logger} from "../../src/logger/logger";
import {type PageAction, PageContext, type PageState, registerPage} from "../../src/solid/PageContext";

class TestPage extends PageContext<{name: string}> {
    protected readonly name = "test";

    constructor(name: string) {
        super({name});
    }

    get upperName(): string {
        return this.state.name.toUpperCase();
    }

    label(): string {
        return `name ${this.state.name}`;
    }

    rename(name: string): void {
        this.setState(state => {
            state.name = name;
        });
    }
}

function Name(props: {page: TestPage}): JSX.Element {
    const page = props.page.action as TestPage;
    return <p>{page.label()}</p>;
}

class LifecyclePage extends PageContext<{events: string[]}> {
    protected readonly name = "lifecycle";
    readonly events: string[] = [];

    constructor(tickInterval = 1000) {
        super({events: []});
        this.tickInterval = tickInterval;
    }

    protected override onEnter(): Promise<void> {
        this.events.push("enter");
        return Promise.resolve();
    }

    protected override onTick(): Promise<void> {
        this.events.push("tick");
        return Promise.resolve();
    }

    protected override onLeave(): Promise<void> {
        this.events.push("leave");
        return Promise.resolve();
    }
}

class DefaultTickPage extends PageContext<object> {
    protected readonly name = "default";
    ticks = 0;

    constructor() {
        super({});
    }

    protected override onTick(): Promise<void> {
        this.ticks++;
        return Promise.reject(new Error("tick failed"));
    }
}

class ParamsPage extends PageContext<object> {
    protected readonly name = "params";
    readonly events: string[] = [];

    constructor() {
        super({});
    }

    protected override onEnter(params: Params): void {
        this.events.push(`enter ${JSON.stringify(params)}`);
    }

    protected override onLeave(): void {
        this.events.push("leave");
    }
}

let dispose: (() => void) | undefined;

async function settle(): Promise<void> {
    await new Promise(resolve => {
        setTimeout(resolve, 20);
    });
    flush();
}

function setup(): void {
    onTestFinished(() => {
        dispose?.();
        dispose = undefined;
        vi.useRealTimers();
    });
}

class LoadingPage extends PageContext<object> {
    protected readonly name = "loading";
    seen: boolean[] = [];

    constructor() {
        super({});
    }

    load(isFail: boolean): Promise<number> {
        return this.withLoading(() => {
            flush();
            this.seen.push(this.loading);
            return isFail ? Promise.reject(new Error("load failed")) : Promise.resolve(1);
        });
    }

    run(work: () => Promise<void>): Promise<void> {
        return this.withLoading(work);
    }
}

describe(PageContext, () => {
    it("sets loading while the work runs and clears it after", async () => {
        setup();
        const page = new LoadingPage();
        await expect(page.load(false)).resolves.toBe(1);
        await expect(page.load(true)).rejects.toThrow("load failed");
        flush();
        expect(page.seen).toStrictEqual([true, true]);
        expect(page.loading).toBe(false);
    });

    it("keeps loading until the last overlapping work ends", async () => {
        setup();
        const page = new LoadingPage();
        const first = Promise.withResolvers<void>();
        const second = Promise.withResolvers<void>();
        const firstWork = page.run(() => first.promise);
        const secondWork = page.run(() => second.promise);
        flush();
        expect(page.loading).toBe(true);

        first.resolve();
        await firstWork;
        flush();
        expect(page.loading).toBe(true);

        second.reject(new Error("load failed"));
        await expect(secondWork).rejects.toThrow("load failed");
        flush();
        expect(page.loading).toBe(false);
    });

    it("gives the page to the children and shows a write", () => {
        setup();
        const page = new TestPage("first");
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <Name page={page} />), root);
        expect(root.textContent).toContain("name first");

        page.rename("second");
        flush();
        expect(root.textContent).toContain("name second");
    });

    it("gives the outer page in a nested page", () => {
        setup();
        const outer = new TestPage("outer");
        const inner = new TestPage("inner");
        const root = document.createElement("div");
        dispose = render(
            () =>
                outer.provide(() =>
                    inner.provide(() => (
                        <>
                            <Name page={outer} />
                            <Name page={inner} />
                        </>
                    ))
                ),
            root
        );
        expect(root.textContent).toContain("name outer");
        expect(root.textContent).toContain("name inner");
    });

    it("throws when the reader is not in the page", () => {
        setup();
        const page = new TestPage("first");
        const other = new TestPage("other");
        const root = document.createElement("div");
        expect(() => {
            dispose = render(() => other.provide(() => <Name page={page} />), root);
        }).toThrow();
    });

    it("gives the page through registerPage", () => {
        setup();
        const page = registerPage(new TestPage("first"));
        function RegisteredName(): JSX.Element {
            const action = page.action as TestPage;
            return (
                <p>
                    {action.label()} store {page.state.name} getter {page.state.upperName}
                </p>
            );
        }
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <RegisteredName />), root);
        expect(root.textContent).toContain("name first store first getter FIRST");

        expect(() => page.action).toThrow();
    });

    it("gives the actions of a parent page to the class of a child page", () => {
        setup();
        const parent = registerPage(new TestPage("first"));
        class ChildPage extends PageContext<object> {
            protected readonly name = "child";

            constructor() {
                super({});
            }

            renameParent(name: string): void {
                this.parentAction(parent).rename(name);
            }
        }
        new ChildPage().renameParent("second");
        flush();
        expect(parent.state.name).toBe("second");
    });

    it("gives state outside the page", () => {
        setup();
        const page = registerPage(new TestPage("first"));
        expect(page.state.name).toBe("first");
        expect(page.state.upperName).toBe("FIRST");
    });

    it("puts each method that returns void or a Promise of void in action and each store field and getter in state", () => {
        setup();
        expectTypeOf<PageAction<TestPage>>().toEqualTypeOf<{rename: (name: string) => void}>();
        expectTypeOf<PageState<TestPage>>().toEqualTypeOf<{name: string} & {upperName: string}>();
    });

    it("calls onTick each tickInterval", () => {
        setup();
        vi.useFakeTimers();
        const page = new LifecyclePage(500);
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <p />), root);
        flush();
        vi.advanceTimersByTime(1000);
        expect(page.events).toStrictEqual(["enter", "tick", "tick"]);
    });

    it("calls onEnter, onTick each second, and onLeave", () => {
        setup();
        vi.useFakeTimers();
        const page = new LifecyclePage();
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <p />), root);
        flush();
        expect(page.events).toStrictEqual(["enter"]);

        vi.advanceTimersByTime(2000);
        expect(page.events).toStrictEqual(["enter", "tick", "tick"]);

        dispose();
        dispose = undefined;
        vi.advanceTimersByTime(1000);
        expect(page.events).toStrictEqual(["enter", "tick", "tick", "leave"]);
    });

    it("gives the route params to onEnter and enters again only when a param changes", async () => {
        setup();
        const layout = new ParamsPage();
        const detail = new ParamsPage();
        let navigate: (path: string) => void = () => undefined;
        const Router = createRouter({
            routes: [
                {
                    path: "/group/:groupId",
                    component: (props: RouteSectionProps) => {
                        navigate = useNavigate();
                        return layout.provide(() => props.children);
                    },
                    children: [{path: "/client/:clientId", component: () => detail.provide(() => <p />)}],
                },
            ],
        });
        window.history.pushState({}, "", "/group/a/client/1");
        const root = document.createElement("div");
        dispose = render(() => <Router />, root);
        await settle();
        const first = 'enter {"groupId":"a","clientId":"1"}';
        expect(layout.events).toStrictEqual([first]);
        expect(detail.events).toStrictEqual([first]);

        navigate("/group/a/client/1?tab=2");
        await settle();
        expect(detail.events).toStrictEqual([first]);

        navigate("/group/a/client/2");
        await settle();
        const second = [first, "leave", 'enter {"groupId":"a","clientId":"2"}'];
        expect(layout.events).toStrictEqual(second);
        expect(detail.events).toStrictEqual(second);
    });

    it("logs each hook with the page name", () => {
        setup();
        vi.useFakeTimers();
        const capture = vi.spyOn(Logger, "capture");
        const page = new LifecyclePage();
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <p />), root);
        flush();
        vi.advanceTimersByTime(1000);
        dispose();
        dispose = undefined;

        expect(capture.mock.calls.map(call => call[0])).toStrictEqual(["lifecycle.onEnter", "lifecycle.onTick", "lifecycle.onLeave"]);
    });

    it("calls onTick each minute by default and gives a hook error to the caller of the log", async () => {
        setup();
        const capture = vi.spyOn(Logger, "capture");
        vi.useFakeTimers();
        const page = new DefaultTickPage();
        const root = document.createElement("div");
        dispose = render(() => page.provide(() => <p />), root);
        flush();

        vi.advanceTimersByTime(59_999);
        expect(page.ticks).toBe(0);
        vi.advanceTimersByTime(1);
        expect(page.ticks).toBe(1);

        vi.useRealTimers();
        await expect(capture.mock.results[1]?.value).rejects.toThrow("tick failed");
    });
});
