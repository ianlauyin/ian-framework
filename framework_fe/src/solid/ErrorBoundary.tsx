import {type Accessor, type Component, Errored} from "solid-js";
import {Logger} from "../logger/logger";
import type {JSX} from "@solidjs/web";

export interface ErrorBoundaryProps {
    children: JSX.Element;
    fallback: Component<{reset: () => void}>;
}

export function ErrorBoundary(props: ErrorBoundaryProps): JSX.Element {
    return (
        <Errored
            fallback={(error: Accessor<unknown>, reset: () => void): JSX.Element => {
                const caught = error();
                const logged = caught instanceof Error ? caught : new Error(String(caught));
                Logger.error("ERROR-BOUNDARY/caughtError", logged);
                const Fallback = props.fallback;
                return <Fallback reset={reset} />;
            }}
        >
            {props.children}
        </Errored>
    );
}
