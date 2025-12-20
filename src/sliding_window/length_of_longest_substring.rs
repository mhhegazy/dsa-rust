use std::collections::HashMap;

pub fn length_of_longest_substring(s: String) -> i32 {
    let mut hash = HashMap::new();
    let mut longest = 0;
    let mut low = -1;
    for (high, char) in s.chars().enumerate() {
        if let Some(i) = hash.insert(char, high as i32) {
            low = low.max(i);
        }
        longest = longest.max(high as i32 - low);
    }
    longest
}

#[cfg(test)]
mod tests {
    use crate::sliding_window::length_of_longest_substring::length_of_longest_substring;

    #[test]
    fn case_1() {
        assert_eq!(length_of_longest_substring("xz2qasze".into()), 6);
    }
}
