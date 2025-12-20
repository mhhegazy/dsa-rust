use std::collections::HashMap;

pub fn is_anagram(s: String, t: String) -> bool {
    let mut hash = HashMap::new();

    for char in s.chars() {
        let entry = hash.entry(char).or_insert(0);
        *entry += 1;
    }

    for char in t.chars() {
        let entry = hash.entry(char).or_insert(0);
        *entry -= 1;
    }

    for a in hash.into_values() {
        if a != 0 {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use crate::array_hashing::is_anagram::is_anagram;

    #[test]
    fn case_1() {
        assert_eq!(is_anagram("anagram".into(), "nagaram".into()), true);
        assert_eq!(is_anagram("rat".into(), "car".into()), false);
    }
}
