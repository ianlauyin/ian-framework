use ian_lint_core::lint::shared_rules::ts::image_import_name;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn imported_image_is_pascal_case() {
    let correct = "
import AlipayImage from \"./asset/alipay.png\";
import Vip0Image from \"./asset/vip-0.svg\";
import clickSound from \"./asset/click.mp3\";
import {createSignal} from \"solid-js\";
import cloneDeep from \"./clone\";
import \"./index.css\";";
    assert!(check(COMPONENT, image_import_name::diagnose, correct).is_empty());

    let source = "
import alipayImage from \"./asset/alipay.png\";
import vip0Image from \"./asset/vip-0.jpg\";
import banner_image from \"./asset/banner.webp\";";
    for path in [COMPONENT, UTIL] {
        let errors = check(path, image_import_name::diagnose, source);
        assert_eq!(
            errors,
            [
                "2 The image import `alipayImage` is not `PascalCase`. | Rename it to `AlipayImage`, and update its uses.",
                "3 The image import `vip0Image` is not `PascalCase`. | Rename it to `Vip0Image`, and update its uses.",
                "4 The image import `banner_image` is not `PascalCase`. | Rename it to `BannerImage`, and update its uses.",
            ],
            "{path}"
        );
    }
}
