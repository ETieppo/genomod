pub fn humanize_identifier(identifier: &str) -> String {
    let characters = identifier.chars().collect::<Vec<_>>();
    let mut words = String::with_capacity(identifier.len() + 8);
    for (index, &character) in characters.iter().enumerate() {
        if matches!(character, '_' | '-' | '.') {
            words.push(' ');
            continue;
        }
        let previous = index.checked_sub(1).map(|previous| characters[previous]);
        let next = characters.get(index + 1).copied();
        let starts_word = character.is_uppercase()
            && previous.is_some_and(|previous| {
                previous.is_lowercase()
                    || previous.is_ascii_digit()
                    || (previous.is_uppercase() && next.is_some_and(char::is_lowercase))
            });
        if starts_word {
            words.push(' ');
        }
        words.push(character);
    }
    let collapsed = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut result = collapsed.chars();
    match result.next() {
        Some(first) => first.to_uppercase().chain(result).collect(),
        None => identifier.to_owned(),
    }
}
