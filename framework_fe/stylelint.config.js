/** @type {import('stylelint').Config} */
export default {
    ignoreFiles: ["**/node_modules/**", "**/dist/**", "**/build/**", "**/coverage/**"],
    extends: ["stylelint-config-standard"],
    rules: {
        "no-descending-specificity": null,
        "rule-empty-line-before": ["always", {except: ["first-nested", "after-single-line-comment"]}],
    },
};
