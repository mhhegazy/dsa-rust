use std::collections::HashMap;

pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<[u8; 26], Vec<String>> = HashMap::with_capacity(strs.len());

    for s in strs {
        let mut key = [0u8; 26];
        for b in s.as_bytes() {
            unsafe {
                *key.get_unchecked_mut((b - b'a') as usize) += 1;
            }
        }
        map.entry(key).or_default().push(s);
    }

    map.into_values().collect()
}

#[cfg(test)]
mod tests {
    use crate::array_hashing::group_anagrams::group_anagrams;

    fn sort_anagram_groups(groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        let mut groups = groups;
        for group in groups.iter_mut() {
            group.sort();
        }
        groups.sort_by(|a, b| a[0].cmp(&b[0]));
        groups
    }

    #[test]
    fn case_1() {
        assert_eq!(
            sort_anagram_groups(group_anagrams(vec![
                "eat".to_string(),
                "tea".to_string(),
                "tan".to_string(),
                "ate".to_string(),
                "nat".to_string(),
                "bat".to_string()
            ])),
            sort_anagram_groups(vec![
                vec!["bat".to_string()],
                vec!["nat".to_string(), "tan".to_string()],
                vec!["ate".to_string(), "eat".to_string(), "tea".to_string()]
            ])
        );
    }
}
