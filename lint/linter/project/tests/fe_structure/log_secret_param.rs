use ian_lint::fe_structure::log_secret_param;

use crate::support::check_sources;

const INDEX: &str = "src/index.tsx";
const MODULE: &str = "src/page/account/context.ts";
const SETUP: &str = "const MASK_PATTERNS = [/password/iu, /account[_-]?number/iu, /(?<=a)b/u];\nLogger.init({maskPatterns: MASK_PATTERNS});";

#[test]
fn a_log_method_takes_no_parameter_with_a_masked_name() {
    let correct = "
class CenterModule extends Module {
    @Loading()
    @Log()
    async updateMoneyPassword(request: UpdateMoneyPasswordAJAXRequest) {}

    @Log()
    async withdraw(tab: Tab, {accountId, moneyPassword}: Form) {}

    @Log()
    async sendSMS(phone: string) {}

    validatePassword(password: string) {}
}";
    assert!(check_sources(log_secret_param::diagnose, &[(INDEX, SETUP), (MODULE, correct)]).is_empty());

    let source = "
class CenterModule extends Module {
    @Loading()
    @Log()
    async updateQQ(qq: string, moneyPassword: string | null) {}

    @Log
    async bind(bankAccountNumber: string) {}
}";
    assert_eq!(
        check_sources(log_secret_param::diagnose, &[(INDEX, SETUP), (MODULE, source)]),
        [
            format!("{MODULE}:5 The log does not mask the parameter `moneyPassword` of the @Log method `updateQQ`. | Move `moneyPassword` into an object parameter."),
            format!("{MODULE}:8 The log does not mask the parameter `bankAccountNumber` of the @Log method `bind`. | Move `bankAccountNumber` into an object parameter."),
        ]
    );
}

#[test]
fn an_app_without_mask_patterns_is_not_checked() {
    let source = "class LoginModule extends Module {\n    @Log()\n    async login(password: string) {}\n}";
    assert!(check_sources(log_secret_param::diagnose, &[(INDEX, "Logger.init({maskPatterns: []});"), (MODULE, source)]).is_empty());
    assert!(check_sources(log_secret_param::diagnose, &[(MODULE, source)]).is_empty());
}

#[test]
fn an_ignore_comment_does_not_stop_the_rule() {
    let source = "class LoginModule extends Module {\n    @Log()\n    // ian-lint-ignore --rule log-secret-param: reason\n    async login(password: string) {}\n}";
    assert_eq!(check_sources(log_secret_param::diagnose, &[(INDEX, SETUP), (MODULE, source)]).len(), 1);
}

#[test]
fn checks_only_the_context_files_of_the_pages() {
    let source = "class LoginPage extends PageContext {\n    @Log\n    async login(password: string) {}\n}";
    for path in ["src/page/context.ts", "src/page/user-layout/home/context.ts"] {
        assert_eq!(check_sources(log_secret_param::diagnose, &[(INDEX, SETUP), (path, source)]).len(), 1, "{path}");
    }
    for path in ["src/page/login/util.ts", "src/page/login/login-context.ts", "src/module/account/context.ts"] {
        assert!(check_sources(log_secret_param::diagnose, &[(INDEX, SETUP), (path, source)]).is_empty(), "{path}");
    }
}
