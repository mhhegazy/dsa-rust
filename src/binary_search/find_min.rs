pub fn find_min(nums: Vec<i32>) -> i32 {
    if nums.len() == 0 {
        return -1;
    }
    let mut low = 0 as usize;
    let mut high = nums.len() - 1;
    let mut min = nums[low];
    while high >= low {
        if nums[low] < nums[high] {
            min = nums[low].min(min);
            break;
        }
        let mid = (high + low) / 2;
        min = nums[mid].min(min);
        if nums[mid] >= nums[low] {
            low = mid + 1
        } else {
            high = mid - 1
        }
    }
    min
}

#[cfg(test)]
mod tests {
    use crate::binary_search::find_min::find_min;

    #[test]
    fn case_1() {
        // rotated 3 times
        assert_eq!(find_min(vec![3, 4, 5, 1, 2]), 1);
        // rotated 4 times
        assert_eq!(find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
        // rotated 4 times
        assert_eq!(find_min(vec![11, 13, 15, 17]), 11);
    }
}
