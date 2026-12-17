use super::*;
use crate::i18n::{fixture_lang, with_language};

const FA: &str = "\tGrays\tخاکستری‌ها\n\tCloud\tابر\n@plural\tGray {n}|Gray {n}\tخاکستری {n}|خاکستری {n}\n";

#[test]
fn built_in_groups_and_presets_show_in_the_interface_language() {
    with_language(fixture_lang("fa", FA), || {
        assert_eq!(group_label("Grays"), "خاکستری‌ها");
        assert_eq!(group_label("Cloud"), "ابر");
        // A family preset's row is one per family, filled with the number, which stays in Latin digits.
        assert_eq!(preset_label("Grays", "Gray_03"), "خاکستری 3");
        assert_eq!(preset_label("Grays", "Gray_14"), "خاکستری 14");
    });
}

#[test]
fn a_group_or_preset_the_user_renamed_is_shown_as_typed() {
    with_language(fixture_lang("fa", FA), || {
        // A name the catalog has no row for stays as it is.
        assert_eq!(preset_label("Basics", "My gradient"), "My gradient");
        // A built-in preset moved into another group is the user's, not the built-in one.
        assert_eq!(preset_label("Basics", "Cloud_01"), "Cloud_01");
        assert_eq!(group_label("Clouds"), "Clouds");
    });
}

#[test]
fn english_shows_the_stored_names() {
    assert_eq!(group_label("Grays"), "Grays");
    assert_eq!(preset_label("Basics", "Foreground to Background"), "Foreground to Background");
}

