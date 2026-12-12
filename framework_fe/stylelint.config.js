/** @type {import('stylelint').Config} */
export default {
    ignoreFiles: ["**/node_modules/**", "**/dist/**", "**/build/**", "**/coverage/**"],
    extends: ["stylelint-config-standard"],
    reportDescriptionlessDisables: true,
    reportInvalidScopeDisables: true,
    reportNeedlessDisables: true,
    reportUnscopedDisables: true,
    // The rules of Stylelint that `stylelint-config-standard` does not set.
    // Not set: the `*-list` and `*-pattern` rules, which need project data, the `*-layout-mappings` rules and
    // `color-no-hex`, and `max-nesting-depth`, `selector-max-*`, `selector-no-qualifying-type`, which `ian-lint` decides.
    rules: {
        "no-descending-specificity": null,
        "rule-empty-line-before": ["always", {except: ["first-nested", "after-single-line-comment"]}],
        "color-named": "never",
        "color-no-invalid-hex": true,
        "declaration-no-important": true,
        "font-weight-notation": "numeric",
        "function-linear-gradient-no-nonstandard-direction": true,
        "function-no-unknown": true,
        "function-url-no-scheme-relative": true,
        "no-unknown-animations": true,
        "no-unknown-custom-media": true,
        "no-unknown-custom-properties": true,
        "relative-selector-nesting-notation": "implicit",
        "time-min-milliseconds": 100,
        "unit-no-unknown": true,
    },
};
