pub fn is_palindrome(s: String) -> bool {
    let mut low = 0 as usize;
    let mut high = s.len() - 1;
    let chars: Vec<char> = s.chars().collect();
    while high > low {
        if !chars[high].is_alphanumeric() {
            high -= 1;
            continue;
        }
        if !chars[low].is_alphanumeric() {
            low += 1;
            continue;
        }

        if chars[high].to_ascii_lowercase() != chars[low].to_ascii_lowercase() {
            return false;
        }
        high -= 1;
        low += 1;
    }
    return true;
}

#[cfg(test)]
mod tests {
    use crate::two_pointers::is_palindrome::is_palindrome;

    #[test]
    fn case_1() {
        assert_eq!(is_palindrome("Was it a car or a cat I saw?".into()), true);
        assert_eq!(is_palindrome("race a car".into()), false);
    }
}
