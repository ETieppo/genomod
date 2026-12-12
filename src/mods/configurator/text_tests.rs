use crate::mods::configurator::text::humanize_identifier;

#[test]
fn splits_camel_case() {
    assert_eq!(
        humanize_identifier("enableFastTravel"),
        "Enable Fast Travel"
    );
}

#[test]
fn keeps_acronyms_together() {
    assert_eq!(humanize_identifier("HTTPServerPort"), "HTTP Server Port");
}

#[test]
fn replaces_separators_with_spaces() {
    assert_eq!(
        humanize_identifier("max_dash-count.value"),
        "Max dash count value"
    );
}

#[test]
fn starts_words_after_digits() {
    assert_eq!(humanize_identifier("slot2Name"), "Slot2 Name");
}

#[test]
fn collapses_repeated_separators() {
    assert_eq!(humanize_identifier("__a__b__"), "A b");
}

#[test]
fn returns_the_input_when_nothing_is_left() {
    assert_eq!(humanize_identifier(""), "");
    assert_eq!(humanize_identifier("__"), "__");
}
