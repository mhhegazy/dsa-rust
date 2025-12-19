// Array - Two Pointers - Greedy
use std::cmp::min;

pub fn max_area(heights: Vec<i32>) -> i32 {
    let mut max: i32 = 0;
    let mut l = 0;
    let mut r = heights.len() - 1;
    while r > l {
        let new_max = min(heights[l], heights[r]) * (r - l) as i32;
        if new_max > max {
            max = new_max;
        }
        if heights[l] > heights[r] {
            r -= 1;
        } else {
            l += 1
        }
    }
    max
}

#[cfg(test)]
mod tests {
    use crate::two_pointers::max_area::max_area;

    #[test]
    fn case_1() {
        assert_eq!(max_area(vec![1, 7, 2, 5, 4, 7, 3, 6]), 36);
        assert_eq!(max_area(vec![8, 7, 2, 1]), 7);
    }
}
