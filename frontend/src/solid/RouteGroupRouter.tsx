import {createRouter, type RouteDefinition, type RouteSectionProps, useLocation, useNavigate} from "@solidjs/router";
import {createEffect, createMemo, Show} from "solid-js";
import {RouteLoadingBoundary} from "./RouteLoadingBoundary";
import type {JSX} from "@solidjs/web";

export interface RouteGroup<Key extends string> {
    key: Key;
    routes: readonly RouteDefinition[];
}

export interface RouteGroupRouterProps<Key extends string> {
    activeKeys: readonly Key[];
    routeGroups: readonly RouteGroup<Key>[];
    fallbackPath: string;
    loadingOverlay: JSX.Element;
}

export function RouteGroupRouter<Key extends string>(props: RouteGroupRouterProps<Key>): JSX.Element {
    const activeGroups = createMemo(() => props.routeGroups.filter(group => props.activeKeys.includes(group.key)), {equals: hasSameKeys});

    return (
        <Show when={activeGroups()} keyed>
            {(groups: RouteGroup<Key>[]): JSX.Element => {
                const Layout = (layoutProps: RouteSectionProps): JSX.Element => <RouteLoadingBoundary loadingOverlay={props.loadingOverlay}>{layoutProps.children}</RouteLoadingBoundary>;
                const Router = createRouter({
                    routes: [
                        {
                            path: "/",
                            component: Layout,
                            children: [...groups.flatMap(group => group.routes), {path: "*", component: () => <Fallback path={props.fallbackPath} />}],
                        },
                    ],
                });
                return <Router />;
            }}
        </Show>
    );
}

function hasSameKeys<Key extends string>(previous: readonly RouteGroup<Key>[], next: readonly RouteGroup<Key>[]): boolean {
    return previous.length === next.length && previous.every((group, index) => group.key === next[index].key);
}

function Fallback(props: {path: string}): JSX.Element {
    const location = useLocation();
    const navigate = useNavigate();
    createEffect(
        () => [location.pathname, props.path] as const,
        ([pathname, path]) => {
            if (pathname === path) {
                return;
            }
            navigate(path, {replace: true});
        }
    );
    return null;
}
