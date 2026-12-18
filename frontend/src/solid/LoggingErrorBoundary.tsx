import {type Accessor, type Component, Errored} from "solid-js";
import {BrowserLogger} from "../logger/logger";
import type {JSX} from "@solidjs/web";

export interface LoggingErrorBoundaryProps {
    children: JSX.Element;
    fallback: Component<{reset: () => void}>;
}

export function LoggingErrorBoundary(props: LoggingErrorBoundaryProps): JSX.Element {
    return (
        <Errored
            fallback={(error: Accessor<unknown>, reset: () => void): JSX.Element => {
                const caught = error();
                const logged = caught instanceof Error ? caught : new Error(String(caught));
                BrowserLogger.error("ERROR-BOUNDARY/caughtError", logged);
                const Fallback = props.fallback;
                return <Fallback reset={reset} />;
            }}
        >
            {props.children}
        </Errored>
    );
}
