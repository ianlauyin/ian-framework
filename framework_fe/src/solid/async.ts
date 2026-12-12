import {type Component, lazy} from "solid-js";

export function async<T extends Component<any>>(load: () => Promise<T>): T {
    return lazy(() => load().then(component => ({default: component})));
}
