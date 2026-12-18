import {fetchJson} from "./fetch-json";

type OptionalPathParamMap = Record<string, any> | null;
type ApiRequestData = Record<string, any> | null;
type ApiJsonResult = Record<string, any> | null;

type InferredPathParams<Url extends string> = Url extends `${string}{${infer Name}}${infer Rest}` ? Record<Name | keyof InferredPathParams<Rest>, string | number | boolean> : Record<never, never>;

type PathParamArguments<Url extends string> = keyof InferredPathParams<Url> extends never ? [pathParams?: OptionalPathParamMap] : [pathParams: InferredPathParams<Url>];

export async function requestApiJson<Url extends string, RequestData extends ApiRequestData = ApiRequestData, ResponseData extends ApiJsonResult = ApiJsonResult>(
    apiPathTemplate: Url,
    method: "GET" | "DELETE" | "POST" | "PUT" | "PATCH",
    requestData?: RequestData,
    ...[pathParams]: PathParamArguments<Url>
): Promise<ResponseData> {
    const isGetOrDelete = method === "GET" || method === "DELETE";

    let requestUrl =
        "/api" +
        apiPathTemplate.replace(/\{(\w+)\}/gu, (_, key) => {
            const value = (pathParams as OptionalPathParamMap)?.[key];
            if (value === undefined || value === null || value === "") {
                throw new Error(`Path param ${key} is required`);
            }
            const text = String(value);
            if (text === "." || text === "..") {
                throw new Error(`Path param ${key} is not valid`);
            }
            return encodeURIComponent(text);
        });
    if (isGetOrDelete && requestData) {
        requestUrl += encodeQueryString(requestData);
    }

    const headers = new Headers();
    if (!isGetOrDelete) {
        headers.set("Content-Type", "application/json");
    }
    return await fetchJson(requestUrl, {
        method,
        headers,
        body: isGetOrDelete ? undefined : JSON.stringify(requestData),
    });
}

function encodeQueryString(requestData: object): string {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(requestData)) {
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
