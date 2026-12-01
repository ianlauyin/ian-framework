import {rawSend} from "./raw-send";

type PathParams = Record<string, any> | null;
type AJAXRequest = Record<string, any> | null;
type AJAXResponse = Record<string, any> | null;

type PathParamValues<Url extends string> = Url extends `${string}{${infer Name}}${infer Rest}` ? Record<Name | keyof PathParamValues<Rest>, string | number | boolean> : Record<never, never>;

type PathParamsArgument<Url extends string> = keyof PathParamValues<Url> extends never ? [pathParams?: PathParams] : [pathParams: PathParamValues<Url>];

export const ajax = async <Url extends string, Req extends AJAXRequest = AJAXRequest, Res extends AJAXResponse = AJAXResponse>(
    url: Url,
    method: "GET" | "DELETE" | "POST" | "PUT" | "PATCH",
    request?: Req,
    ...[pathParams]: PathParamsArgument<Url>
): Promise<Res> => {
    const isGetOrDelete = method === "GET" || method === "DELETE";

    let parsedUrl =
        "/api" +
        url.replace(/\{(\w+)\}/gu, (_, key) => {
            const value = (pathParams as PathParams)?.[key];
            if (value === undefined || value === null || value === "") {
                throw new Error(`Path param ${key} is required`);
            }
            const text = String(value);
            if (text === "." || text === "..") {
                throw new Error(`Path param ${key} is not valid`);
            }
            return encodeURIComponent(text);
        });
    if (isGetOrDelete && request) {
        parsedUrl += queryString(request);
    }

    const headers = new Headers();
    if (!isGetOrDelete) {
        headers.set("Content-Type", "application/json");
    }
    return await rawSend(parsedUrl, {
        method,
        headers,
        body: isGetOrDelete ? undefined : JSON.stringify(request),
    });
};

function queryString(request: object): string {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(request)) {
        for (const item of Array.isArray(value) ? value : [value]) {
            if (item === undefined || item === null) {
                continue;
            }
            if (typeof item === "object" && !(item instanceof Date)) {
                throw new Error(`Query param ${key} is not valid`);
            }
            query.append(key, item instanceof Date ? item.toISOString() : String(item));
        }
    }
    const text = query.toString();
    return text === "" ? "" : `?${text}`;
}
