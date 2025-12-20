pub fn search(nums: Vec<i32>, target: i32) -> i32 {
    let mut low = 0;
    let mut high = nums.len() - 1;
    while low <= high {
        let mid = (low + high) / 2;
        if nums[mid] == target {
            return mid as i32;
        }
        if nums[mid] >= nums[low] {
            if target > nums[mid] || target < nums[low] {
                low = mid + 1;
            } else {
                high = mid - 1;
            }
        } else {
            if target < nums[mid] || target > nums[high] {
                high = mid - 1;
            } else {
                low = mid + 1;
            }
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use crate::binary_search::search::search;

    #[test]
    fn case_1() {
        // rotated 3 times
        assert_eq!(search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
        // rotated 4 times
        assert_eq!(search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
        // rotated 4 times
        assert_eq!(search(vec![1], 0), -1);
    }
}
