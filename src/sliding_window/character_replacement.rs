// Hash Table, String, Sliding Window
use std::collections::HashMap;

pub fn character_replacement(s: String, k: i32) -> i32 {
    let mut count = HashMap::new();
    let mut res = 0;
    let mut left = 0;
    let mut maxf = 0;
    let chars: Vec<char> = s.chars().collect();
    for right in 0..chars.len() {
        let entry = count.entry(chars[right]).or_insert(0);
        *entry += 1;
        maxf = maxf.max(*entry);
        while (right - left + 1) - maxf > k as usize {
            let entry = count.entry(chars[left]).or_insert(0);
            *entry -= 1;
            left += 1;
        }
        res = res.max(right - left + 1);
    }

    return res as i32;
}

#[cfg(test)]
mod tests {
    use crate::sliding_window::character_replacement::character_replacement;

    #[test]
    fn case_1() {
        assert_eq!(character_replacement("XYYX".into(), 2), 4);
        assert_eq!(character_replacement("AAABABB".into(), 1), 5);
        assert_eq!(character_replacement("AABABBA".into(), 1), 4);
    }
}
