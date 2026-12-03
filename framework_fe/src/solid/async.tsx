import {useIsRouting} from "@solidjs/router";
import {type Component, lazy, Loading as Suspense} from "solid-js";
import type {JSX} from "@solidjs/web";

export interface AsyncContentProps {
    children?: JSX.Element;
    loadingOverlay: JSX.Element;
}

export function async<T extends Component<any>>(load: () => Promise<T>): T {
    return lazy(() => load().then(component => ({default: component})));
}

export function AsyncContent(props: AsyncContentProps): JSX.Element {
    const isRouting = useIsRouting();
    const isPending = (): boolean => isRouting();
    return (
        <Suspense fallback={props.loadingOverlay}>
            <div style={{position: "relative", height: "100%"}} aria-busy={isPending() ? "true" : "false"}>
                <div
                    style={{
                        height: "100%",
                        opacity: isPending() ? 0.5 : 1,
                        "pointer-events": isPending() ? "none" : undefined,
                    }}
                >
                    {props.children}
                </div>
                {isPending() ? (
                    <div
                        style={{
                            position: "absolute",
                            inset: "0",
                            display: "flex",
                            "align-items": "center",
                            "justify-content": "center",
                        }}
                    >
                        {props.loadingOverlay}
                    </div>
                ) : null}
            </div>
        </Suspense>
    );
}
