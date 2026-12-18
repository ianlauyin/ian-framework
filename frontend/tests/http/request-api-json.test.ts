import {describe, expect, it, vi} from "vitest";
import {requestApiJson} from "../../src";

type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;

describe(requestApiJson, () => {
    it("sends GET requests with query parameters", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            text: async () => "[]",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "GET");

        expect(fetchMock).toHaveBeenCalledWith("/api/item", expect.objectContaining({method: "GET", credentials: "same-origin"}));
    });

    it("leaves out undefined query values", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            text: async () => "[]",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "GET", {page: 2, filter: undefined});

        expect(fetchMock).toHaveBeenCalledWith("/api/item?page=2", expect.anything());
    });

    it("leaves out null query values and sends each item of an array", async () => {
        const fetchMock = vi.fn().mockResolvedValue({ok: true, status: 204, text: async () => ""});
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "GET", {filter: null, tag: ["a", "b", null], page: 0});

        expect(fetchMock).toHaveBeenCalledWith("/api/item?tag=a&tag=b&page=0", expect.anything());
    });

    it("refuses a query value that is an object", async () => {
        const fetchMock = vi.fn();
        vi.stubGlobal("fetch", fetchMock);

        await expect(requestApiJson("/item", "GET", {filter: {name: "a"}})).rejects.toThrow("Query param filter is not valid");
        await expect(requestApiJson("/item", "GET", {filter: [{name: "a"}]})).rejects.toThrow("Query param filter is not valid");
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("adds no question mark when there is no query value", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            text: async () => "[]",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "GET", {});
        await requestApiJson("/item", "GET", {filter: undefined});

        expect(fetchMock).toHaveBeenNthCalledWith(1, "/api/item", expect.anything());
        expect(fetchMock).toHaveBeenNthCalledWith(2, "/api/item", expect.anything());
    });

    it("substitutes path parameters and sends JSON bodies for PUT requests", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 204,
            text: async () => "",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item/{id}", "PUT", {name: "Alice"}, {id: "item-1"});

        expect(fetchMock).toHaveBeenCalledWith(
            "/api/item/item-1",
            expect.objectContaining({
                method: "PUT",
                body: JSON.stringify({name: "Alice"}),
            })
        );
        expect(fetchMock.mock.calls[0][1].headers.get("Content-Type")).toBe("application/json");
    });

    it("sends a JSON body for PATCH requests", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 204,
            text: async () => "",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "PATCH", {name: "Alice"});

        expect(fetchMock).toHaveBeenCalledWith("/api/item", expect.objectContaining({method: "PATCH", body: JSON.stringify({name: "Alice"})}));
        expect(fetchMock.mock.calls[0][1].headers.get("Content-Type")).toBe("application/json");
    });

    it("puts the path param value 0 in the URL", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            text: async () => "",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/x/{id}", "GET", null, {id: 0});

        expect(fetchMock).toHaveBeenCalledWith("/api/x/0", expect.anything());
    });

    it("encodes path param values", async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            text: async () => "",
        });
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/x/{id}", "GET", null, {id: "a/b"});

        expect(fetchMock).toHaveBeenCalledWith("/api/x/a%2Fb", expect.anything());
    });

    it.each([undefined, null, ""])("throws and sends no request when a path param is %j", async value => {
        const fetchMock = vi.fn();
        vi.stubGlobal("fetch", fetchMock);

        await expect(requestApiJson("/x/{id}", "GET", null, {id: value} as any)).rejects.toThrow("Path param id is required");
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("sends a Date in the query as an ISO text", async () => {
        const fetchMock = vi.fn().mockResolvedValue({ok: true, status: 204, text: async () => ""});
        vi.stubGlobal("fetch", fetchMock);

        await requestApiJson("/item", "GET", {since: new Date("2026-10-25T12:00:00Z")});

        expect(fetchMock).toHaveBeenCalledWith("/api/item?since=2026-10-25T12%3A00%3A00.000Z", expect.anything());
    });

    it("gives the response type from the target and checks the path params", async () => {
        const fetchMock = vi.fn().mockResolvedValue({ok: true, status: 200, text: async () => JSON.stringify({name: "Alice"})});
        vi.stubGlobal("fetch", fetchMock);

        const item: {name: string} = await requestApiJson("/item/{id}", "GET", null, {id: 1});
        expect(item.name).toBe("Alice");

        const checks: [
            Equal<Parameters<typeof requestApiJson<"/item/{id}">>["length"], 4>,
            Equal<Parameters<typeof requestApiJson<"/item/{id}">>[3], {id: string | number | boolean}>,
            Equal<Parameters<typeof requestApiJson<"/a/{id}/b/{key}">>[3], {id: string | number | boolean; key: string | number | boolean}>,
            Equal<Parameters<typeof requestApiJson<"/item">>["length"], 2 | 3 | 4>,
        ] = [true, true, true, true];
        expect(checks).toHaveLength(4);
    });

    it("refuses a path param that is a dot segment", async () => {
        const fetchMock = vi.fn();
        vi.stubGlobal("fetch", fetchMock);

        for (const id of [".", ".."]) {
            await expect(requestApiJson("/item/{id}", "GET", null, {id})).rejects.toThrow("not valid");
        }
        expect(fetchMock).not.toHaveBeenCalled();
    });
});
