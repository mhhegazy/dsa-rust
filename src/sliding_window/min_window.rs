// use std::collections::HashMap;

fn hash(c: char) -> usize {
    let c = c as u8;
    if c >= b'a' {
        (c - b'a') as usize
    } else {
        (c - b'A' + 26) as usize
    }
}

pub fn min_window(s: String, t: String) -> String {
    // first try
    // if t.is_empty() {
    //     return String::new();
    // }
    // let mut counts = HashMap::new();
    // let mut window = HashMap::new();
    // let s_chars: Vec<char> = s.chars().collect();
    // for c in t.chars() {
    //     *counts.entry(c).or_insert(0) += 1
    // }

    // let need = counts.len();
    // let mut have = 0;
    // let mut res = (-1_isize, -1_isize);
    // let mut res_len = f32::MAX;
    // let mut l = 0;
    // for r in 0..s.len() {
    //     let right_c = s_chars[r];
    //     *window.entry(right_c).or_insert(0) += 1;
    //     if counts.contains_key(&right_c) && window[&right_c] == counts[&right_c] {
    //         have += 1;
    //     }
    //     while have == need {
    //         let len = (r - l) as f32 + 1_f32;
    //         if len < res_len {
    //             res = (l as isize, r as isize);
    //             res_len = len;
    //         }
    //         let left_c = s_chars[l];
    //         *window.entry(left_c).or_insert(0) -= 1;
    //         if counts.contains_key(&left_c) && window[&left_c] < counts[&left_c] {
    //             have -= 1
    //         }
    //         l += 1
    //     }
    // }
    // let (l, r) = res;
    // if res_len != f32::MAX {
    //     s[l as usize..=r as usize].to_string()
    // } else {
    //     String::new()
    // }

    // cheat
    let s_vec: Vec<usize> = s.chars().map(|c| hash(c)).collect();
    let mut counts = t
        .chars()
        .map(|c| hash(c))
        .fold(vec![0i32; 52usize], |mut acc, c| {
            acc[c] += 1;
            acc
        });
    let mut unique = counts.iter().filter(|x| **x > 0).count();

    let mut bounds = (0, 0);
    let mut min_len = s.len() + 1;
    let mut back = 0;

    for (front, &c) in s_vec.iter().enumerate() {
        counts[c] -= 1;

        if counts[c] == 0 {
            unique -= 1;
        }

        while unique == 0 {
            if min_len > front - back {
                bounds = (back, front + 1);
                min_len = front - back;
            }

            counts[s_vec[back]] += 1;

            if counts[s_vec[back]] > 0 {
                unique += 1;
            }

            back += 1;
        }
    }

    s[bounds.0..bounds.1].to_string()
}

#[cfg(test)]
mod tests {
    use crate::sliding_window::min_window::min_window;
    #[test]
    fn case_1() {
        assert_eq!(
            min_window("OUZODYXAZV".into(), "XYZ".into()),
            "YXAZ".to_string()
        );
    }
}
