import {createRouter, type RouteSectionProps, useNavigate} from "@solidjs/router";
import {type JSX, render} from "@solidjs/web";
import {flush} from "solid-js";
import {describe, expect, it, onTestFinished} from "vitest";
import {lazyComponent} from "../../src/solid/lazy-component";
import {RouteLoadingBoundary} from "../../src/solid/RouteLoadingBoundary";

let dispose: (() => void) | undefined;
let navigate: ((path: string) => void) | undefined;

function Home(): JSX.Element {
    return <p>home page</p>;
}

function Account(): JSX.Element {
    return <p>account page</p>;
}

function AccountCenter(props: {id: string}): JSX.Element {
    return <p>center {props.id}</p>;
}

function defer<T>(): {promise: Promise<T>; resolve: (value: T) => void} {
    let resolve: (value: T) => void = () => undefined;
    const promise = new Promise<T>(done => {
        resolve = done;
    });
    return {promise, resolve};
}

function Layout(props: RouteSectionProps): JSX.Element {
    navigate = useNavigate();
    return (
        <div>
            <p>chrome</p>
            <RouteLoadingBoundary loadingOverlay={<p>loading overlay</p>}>{props.children}</RouteLoadingBoundary>
        </div>
    );
}

function mount(path: string, home: () => Promise<typeof Home>, account: () => Promise<typeof Account>): HTMLElement {
    window.history.pushState({}, "", path);
    const Router = createRouter({
        routes: [
            {
                path: "/",
                component: Layout,
                children: [
                    {path: "/", component: lazyComponent(home)},
                    {path: "/account", component: lazyComponent(account)},
                ],
            },
        ],
    });
    const root = document.createElement("div");
    dispose = render(() => <Router />, root);
    flush();
    return root;
}

function fadedOutlet(root: HTMLElement): HTMLElement | undefined {
    return [...root.querySelectorAll("div")].find(element => element.style.opacity === "0.5");
}

function chrome(root: HTMLElement): HTMLElement | undefined {
    return [...root.querySelectorAll("p")].find(element => element.textContent === "chrome");
}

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
        navigate = undefined;
        window.history.pushState({}, "", "/");
    });
}

describe(lazyComponent, () => {
    it("shows the loading overlay for the outlet and keeps the chrome until the named page loads", async () => {
        setup();
        const home = defer<typeof Home>();
        const root = mount(
            "/",
            () => home.promise,
            () => Promise.resolve(Account)
        );
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("loading overlay");
        expect(root.textContent).not.toContain("home page");
        expect(fadedOutlet(root)).toBeUndefined();

        home.resolve(Home);
        await settle();
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("home page");
        expect(root.textContent).not.toContain("loading overlay");
        expect(fadedOutlet(root)).toBeUndefined();
        const busy = root.querySelector<HTMLElement>("[aria-busy='false']");
        expect(busy?.style.height).toBe("100%");
        expect(busy?.querySelector<HTMLElement>(":scope > div")?.style.height).toBe("100%");
    });

    it("keeps the current page, dims the outlet, and shows the loading overlay on a later navigation", async () => {
        setup();
        const home = defer<typeof Home>();
        const account = defer<typeof Account>();
        const root = mount(
            "/",
            () => home.promise,
            () => account.promise
        );
        home.resolve(Home);
        await settle();
        expect(root.textContent).toContain("home page");
        expect(root.textContent).not.toContain("loading overlay");

        navigate?.("/account");
        await settle();
        const faded = fadedOutlet(root);
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("home page");
        expect(root.textContent).toContain("loading overlay");
        expect(root.textContent).not.toContain("account page");
        expect(faded?.textContent).toContain("home page");
        expect(faded?.style.pointerEvents).toBe("none");
        const chromeNode = chrome(root);
        expect(chromeNode !== undefined && faded?.contains(chromeNode)).toBe(false);
        expect(faded?.parentElement?.getAttribute("aria-busy")).toBe("true");

        account.resolve(Account);
        await settle();
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("account page");
        expect(root.textContent).not.toContain("home page");
        expect(root.textContent).not.toContain("loading overlay");
        expect(fadedOutlet(root)).toBeUndefined();
        expect(root.querySelector("[aria-busy='true']")).toBeNull();
        expect(root.querySelector("[aria-busy='false']")).toBeTruthy();
    });

    it("shows a ready outlet and keeps the chrome", async () => {
        setup();
        const root = mount(
            "/account",
            () => Promise.resolve(Home),
            () => Promise.resolve(Account)
        );
        await settle();
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("account page");
        expect(root.textContent).not.toContain("loading overlay");
        expect(fadedOutlet(root)).toBeUndefined();
    });

    it("renders a named page that receives props", async () => {
        setup();
        const Center = lazyComponent(() => Promise.resolve(AccountCenter));
        window.history.pushState({}, "", "/");
        const Router = createRouter({
            routes: [
                {
                    path: "/",
                    component: () => (
                        <RouteLoadingBoundary loadingOverlay={<p>loading overlay</p>}>
                            <Center id="7" />
                        </RouteLoadingBoundary>
                    ),
                },
            ],
        });
        const root = document.createElement("div");
        dispose = render(() => <Router />, root);
        await settle();
        expect(root.textContent).toContain("center 7");
        expect(root.textContent).not.toContain("loading overlay");
    });
});
