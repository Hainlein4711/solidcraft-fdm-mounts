//! What SolidCraft leaves to the plugin: naming the field in an error message.

include!(concat!(env!("OUT_DIR"), "/titles.rs"));

/// A field's title in the dialog, without a closing hint such as "(0 = none)".
fn short(title: &str) -> &str {
    match title.rfind(" (") {
        Some(at) if at > 0 && title.ends_with(')') => &title[..at],
        _ => title,
    }
}

/// `reason` with the field's dialog title in front, and titles instead of parameter names inside.
/// SolidCraft shows the reason alone, so without this nobody sees which field is meant.
pub fn explain(entry: &str, field: &str, reason: &str) -> String {
    let mut fields: Vec<(&str, &str)> = TITLES
        .iter()
        .filter(|(e, _, _)| *e == entry)
        .map(|(_, key, title)| (*key, short(title)))
        .collect();
    // The longest names first: `cutout_1_face` holds `cutout_1`.
    fields.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
    let mut text = reason.to_string();
    for (key, title) in fields.iter().filter(|(key, _)| key.contains('_')) {
        text = text.replace(key, title);
    }
    match fields.iter().find(|(key, _)| *key == field) {
        Some((_, title)) => format!("{title}: {text}"),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_name_the_field_as_the_dialog_does() {
        assert!(!TITLES.is_empty());
        for (entry, key, title) in TITLES {
            assert_eq!(
                explain(entry, key, "must be at least 2"),
                format!("{}: must be at least 2", short(title))
            );
        }
    }

    #[test]
    fn a_field_without_a_title_keeps_the_plain_reason() {
        assert_eq!(explain("no-such-entry", "params", "must be an object"), "must be an object");
    }
}
