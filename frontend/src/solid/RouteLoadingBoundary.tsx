import {useIsRouting} from "@solidjs/router";
import {Loading as Suspense} from "solid-js";
import type {JSX} from "@solidjs/web";

export interface RouteLoadingBoundaryProps {
    children?: JSX.Element;
    loadingOverlay: JSX.Element;
}

export function RouteLoadingBoundary(props: RouteLoadingBoundaryProps): JSX.Element {
    const isRouting = useIsRouting();
    return (
        <Suspense fallback={props.loadingOverlay}>
            <div style={{position: "relative", height: "100%"}} aria-busy={isRouting() ? "true" : "false"}>
                <div
                    style={{
                        height: "100%",
                        opacity: isRouting() ? 0.5 : 1,
                        "pointer-events": isRouting() ? "none" : undefined,
                    }}
                >
                    {props.children}
                </div>
                {isRouting() ? (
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
