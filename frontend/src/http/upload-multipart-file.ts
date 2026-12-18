import {fetchJson} from "./fetch-json";

export function uploadMultipartFile<ResponseData>(url: string, formField: string, file: File): Promise<ResponseData> {
    const body = new FormData();
    body.append(formField, file);
    return fetchJson(url, {method: "POST", headers: new Headers({Accept: "application/json"}), body});
}
