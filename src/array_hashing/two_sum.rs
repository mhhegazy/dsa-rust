use std::collections::HashMap;

pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let mut mp: HashMap<&i32, usize> = HashMap::new();
    for (index, num) in numbers.iter().enumerate() {
        if let Some(match_index) = mp.get(&(target - num)) {
            return vec![*match_index as i32 + 1_i32, index.clone() as i32 + 1];
        }
        mp.insert(num, index);
    }
    return vec![];
}

#[cfg(test)]
mod tests {
    use crate::array_hashing::two_sum::two_sum;

    #[test]
    fn case_1() {
        assert_eq!(two_sum(vec![2, 7, 11, 15], 9,), vec![1, 2]);
        assert_eq!(two_sum(vec![2, 3, 4], 6,), vec![1, 3]);
    }
}
