//! How the built-in style library's groups are named on screen.
//!
//! The stored names stay English (saved documents, preset files and the automation interface key on
//! them); only what the Styles panel and the Layer Style dialog's style picker show goes through the
//! translation catalog. A name the user chose is shown as it is: a group is translated only while it
//! carries the built-in group's name.

/// What to show for the style group `name`: the translation of a built-in group's name, else `name`.
pub(crate) fn group_label(name: &str) -> String {
    match name {
        "Basics" => tl!("Basics"),
        "Text Effects" => tl!("Text Effects"),
        "Buttons" => tl!("Buttons"),
        _ => name,
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::group_label;

    #[test]
    fn built_in_groups_translate_and_other_names_stay() {
        let french = crate::i18n::fixture_lang("fr", "\tBasics\tFondamentaux\n\tText Effects\tEffets de texte\n");
        let labels =
            crate::i18n::with_language(french, || (group_label("Basics"), group_label("Text Effects"), group_label("Buttons"), group_label("My Styles")));
        assert_eq!(labels, ("Fondamentaux".into(), "Effets de texte".into(), "Buttons".into(), "My Styles".into()));
    }
}
