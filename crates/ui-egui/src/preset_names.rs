//! How the built-in gradient library's groups and presets are named on screen (#24567).
//!
//! The stored names stay English (saved documents, preset files and the automation interface key on
//! them); only what the Gradients panel, the gradient picker and the Gradient Map editor show goes
//! through the translation catalog. A name the user chose is shown as it is: a group or preset only
//! shows a translation while it still carries the built-in group's and the built-in preset's name.

use crate::i18n::{current, t, trn};

/// A colour family: its group, the prefix of its presets' `Family_NN` names, and the catalog row's
/// source. `{n}` is the number, which stays in Latin digits because `trn` writes it in `0`–`9`.
const FAMILIES: [(&str, &str, &str); 9] = [
    ("Blues", "Blue_", "Blue {n}"),
    ("Purples", "Purple_", "Purple {n}"),
    ("Pinks", "Pink_", "Pink {n}"),
    ("Reds", "Red_", "Red {n}"),
    ("Oranges", "Orange_", "Orange {n}"),
    ("Greens", "Green_", "Green {n}"),
    ("Grays", "Gray_", "Gray {n}"),
    ("Iridescent", "Iridescent_", "Iridescent {n}"),
    ("Pastels", "Pastels_", "Pastels {n}"),
];

/// What to show for the gradient group `name`: the translation of a built-in group's name, else `name`.
pub(crate) fn group_label(name: &str) -> String {
    match name {
        "Basics" | "Blues" | "Purples" | "Pinks" | "Reds" | "Oranges" | "Greens" | "Grays" | "Cloud" | "Iridescent" | "Pastels"
        | "Neutrals" => t(name),
        _ => name,
    }
    .to_string()
}

/// What to show for the gradient preset `name` in group `group`: the translation of a built-in
/// preset's name, else `name`.
pub(crate) fn preset_label(group: &str, name: &str) -> String {
    // A family preset (`Gray_03`) takes its family's row, filled with its number.
    if let Some((_, prefix, source)) = FAMILIES.iter().find(|(family, prefix, _)| *family == group && number(prefix, name).is_some())
        && let Some(n) = number(prefix, name)
    {
        return trn(current(), n.into(), source, source).replace("{n}", &n.to_string());
    }
    match name {
        "Foreground to Background" | "Foreground to Transparent" | "Black, White" | "Off white_01" | "Off white_02" | "Sand_01" | "Sand_02" => {
            t(name)
        }
        _ => name,
    }
    .to_string()
}

/// The number in a `prefix_NN` name.
fn number(prefix: &str, name: &str) -> Option<u32> {
    name.strip_prefix(prefix)?.parse().ok()
}

#[cfg(test)]
#[path = "preset_names_tests.rs"]
mod tests;
