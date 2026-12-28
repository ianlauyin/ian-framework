import {createRouter, type RouteSectionProps, useNavigate} from "@solidjs/router";
import {type JSX, render} from "@solidjs/web";
import {flush, lazy} from "solid-js";
import {describe, expect, it, onTestFinished} from "vitest";
import {AsyncContent} from "../../src/solid/AsyncContent";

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
            <AsyncContent loadingOverlay={<p>loading overlay</p>}>{props.children}</AsyncContent>
        </div>
    );
}

function mount(path: string, home: () => Promise<{Home: typeof Home}>, account: () => Promise<{Account: typeof Account}>): HTMLElement {
    window.history.pushState({}, "", path);
    const Router = createRouter({
        routes: [
            {
                path: "/",
                component: Layout,
                children: [
                    {path: "/", component: lazy(home, {export: "Home"})},
                    {path: "/account", component: lazy(account, {export: "Account"})},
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

describe(AsyncContent, () => {
    it("shows the loading overlay for the outlet and keeps the chrome until the named page loads", async () => {
        setup();
        const home = defer<{Home: typeof Home}>();
        const root = mount(
            "/",
            () => home.promise,
            () => Promise.resolve({Account})
        );
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("loading overlay");
        expect(root.textContent).not.toContain("home page");
        expect(fadedOutlet(root)).toBeUndefined();

        home.resolve({Home});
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
        const home = defer<{Home: typeof Home}>();
        const account = defer<{Account: typeof Account}>();
        const root = mount(
            "/",
            () => home.promise,
            () => account.promise
        );
        home.resolve({Home});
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

        account.resolve({Account});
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
            () => Promise.resolve({Home}),
            () => Promise.resolve({Account})
        );
        await settle();
        expect(root.textContent).toContain("chrome");
        expect(root.textContent).toContain("account page");
        expect(root.textContent).not.toContain("loading overlay");
        expect(fadedOutlet(root)).toBeUndefined();
    });

    it("renders a named page that receives props", async () => {
        setup();
        const Center = lazy(() => Promise.resolve({AccountCenter}), {export: "AccountCenter"});
        window.history.pushState({}, "", "/");
        const Router = createRouter({
            routes: [
                {
                    path: "/",
                    component: () => (
                        <AsyncContent loadingOverlay={<p>loading overlay</p>}>
                            <Center id="7" />
                        </AsyncContent>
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
