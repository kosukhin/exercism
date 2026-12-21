use std::collections::{HashSet, HashMap};

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let word_print = word_letter_print(word);
    let mut result = HashSet::new();
    let word_in_lowercase = word.to_lowercase();

    for &candidate in possible_anagrams {
        if word_in_lowercase == candidate.to_lowercase() {
            continue;
        }
        let candidate_print = word_letter_print(candidate);
        if word_print == candidate_print {
            result.insert(candidate);
        }
    }

    result
}

fn word_letter_print(word: &str) -> HashMap<char, usize> {
    let mut print = HashMap::new();
    for ch in word.chars().flat_map(|c| c.to_lowercase()) {
        *print.entry(ch).or_insert(0) += 1;
    }
    print
}
