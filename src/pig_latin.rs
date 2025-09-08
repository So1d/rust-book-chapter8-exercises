pub fn piglatinize(word: &mut String) {
    let mut store = String::new();

    for char in word.clone().chars() {
        if matches!(char.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u') {
            break;
        } else {
            store.push(char);
            word.remove(0);
        }
    }

    let piglatin = if store.is_empty() {
        format!("{}-hay!", word)
    } else {
        format!("{}-{}ay", word, store)
    };
    *word = piglatin;
}
