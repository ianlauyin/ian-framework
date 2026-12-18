export function watchNavigation(report: (url: string) => void): void {
    const navigated = (): void => report(window.location.href);
    navigated();
    const history = window.history;
    const pushState = history.pushState.bind(history);
    const replaceState = history.replaceState.bind(history);
    history.pushState = (...args): void => {
        pushState(...args);
        navigated();
    };
    history.replaceState = (...args): void => {
        replaceState(...args);
        navigated();
    };
    window.addEventListener("popstate", navigated);
}
