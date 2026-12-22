use ian_lint::ts::file_name;

use crate::support::check;

const COMPONENT: &str = "export function Login(): JSX.Element {\n    return <div />;\n}";

#[test]
fn ajax_file_has_a_snake_case_name() {
    for path in ["src/util/ajax/api/client_group.ts", "src/util/ajax/api/team/member_invite.ts", "src/util/ajax/view/client_view.ts"] {
        assert!(check(path, file_name::diagnose, "export interface A {}").is_empty(), "{path}");
    }
    assert_eq!(
        check("src/util/ajax/api/client-group.ts", file_name::diagnose, "export function clientGroupAjax(): void {}"),
        ["1 The file name `client-group` is not `snake_case`. | Give the file the name of the Rust file that it copies."]
    );
    assert_eq!(check("src/util/ajax/view/clientView.ts", file_name::diagnose, "").len(), 1);
    // `shared-type.ts` is not a copy of a Rust file.
    assert!(check("src/util/ajax/shared-type.ts", file_name::diagnose, "").is_empty());
    assert_eq!(check("src/util/ajax/shared_type.ts", file_name::diagnose, "").len(), 1);
}

#[test]
fn name_that_a_different_rule_gives_is_not_checked() {
    assert!(check("src/module/client-detail/index.ts", file_name::diagnose, "export class ClientDetailModule {}").is_empty());
    assert!(check("src/i18n/zh-Hans/index.ts", file_name::diagnose, "export const ZH_HANS = {};").is_empty());
    assert!(check("src/page/login/Main/index.tsx", file_name::diagnose, COMPONENT).is_empty());
    assert!(check("src/page/user-layout/home/index.tsx", file_name::diagnose, COMPONENT).is_empty());
}

#[test]
fn each_other_file_has_the_name_of_the_shared_rule() {
    assert_eq!(
        check("src/page/login/Main/Form/index.tsx", file_name::diagnose, COMPONENT),
        ["1 The file exports only `Login`, but the folder name is `Form`. | Rename the folder to `Login`, and update the imports."]
    );
    assert_eq!(check("src/module/client-detail/type.ts", file_name::diagnose, "export class ClientDetail {}").len(), 1);
    assert_eq!(check("src/i18n/zh-Hans/page/toolMeta.ts", file_name::diagnose, "").len(), 1);
    assert_eq!(check("src/util/toolMeta.ts", file_name::diagnose, "").len(), 1);
}
