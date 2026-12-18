import {describe, expect, it} from "vitest";
import {LogRedactor} from "../../src/logger/mask";

describe(LogRedactor, () => {
    it("masks every match when the pattern has no g flag", () => {
        const mask = new LogRedactor([/secret/iu]);

        expect(mask.redactText("secret and SECRET")).toBe("*** and ***");
    });

    it("masks the value of a URL parameter when the key matches", () => {
        const mask = new LogRedactor([/token/iu, /secret/iu]);

        expect(mask.redactUrl("https://app.example/home?a=1&token=abc&b=2#access_token=xyz&c=3")).toBe("https://app.example/home?a=1&token=***&b=2#access_token=***&c=3");
    });

    it("masks a match in the path and in a parameter value of a URL", () => {
        const mask = new LogRedactor([/secret/iu]);

        expect(mask.redactUrl("https://app.example/secret/home?a=secret")).toBe("https://app.example/***/home?a=***");
        expect(mask.redactUrl("https://app.example/secret")).toBe("https://app.example/***");
    });

    it("masks the value of a nested key in the JSON text and does not throw", () => {
        const mask = new LogRedactor([/password/iu]);
        const circular: {self?: unknown} = {};
        circular.self = circular;

        expect(mask.stringifyRedactedArgs(["a1", 2, {user: {newPassword: "x", name: "n"}}, null, undefined])).toBe('["a1",2,{"user":{"newPassword":"***","name":"n"}},null,null]');
        expect(mask.stringifyRedactedArgs([])).toBe("[]");
        expect(mask.stringifyRedactedArgs([circular])).toContain("[failed to stringify: ");
    });
});
