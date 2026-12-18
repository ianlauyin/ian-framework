import {classifyHttpFailure, wrapFetchFailure} from "./http-errors";

const OBJECT_URL_REVOKE_DELAY_MS = 40_000;

export async function downloadFile(url: string, fileName: string): Promise<void> {
    let response: Response;
    let body: Blob;
    try {
        response = await fetch(url, {credentials: "same-origin"});
        body = await response.blob();
    } catch (error) {
        throw wrapFetchFailure(error, url);
    }
    if (!response.ok) {
        throw classifyHttpFailure(response.status, await body.text(), url);
    }

    const href = URL.createObjectURL(body);
    const link = document.createElement("a");
    link.href = href;
    link.download = fileName;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(href), OBJECT_URL_REVOKE_DELAY_MS);
}
