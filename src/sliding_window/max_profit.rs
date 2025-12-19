// Array - Dynamic Programming
use std::cmp::{max, min};

pub fn max_profit(prices: Vec<i32>) -> i32 {
    // brute force
    // let mut max = 0;
    // for buy_day in 0..prices.len() {
    //     for sell_day in buy_day..prices.len() {
    //         let profit = prices[sell_day] - prices[buy_day];
    //         if profit > max {
    //             max = profit;
    //         }
    //     }
    // }
    let mut max_profit = 0;
    let mut min_buy = prices[0];
    for day in 0..prices.len() {
        max_profit = max(max_profit, prices[day] - min_buy);
        min_buy = min(min_buy, prices[day]);
    }
    max_profit
}

#[cfg(test)]
mod tests {
    use crate::sliding_window::max_profit::max_profit;

    #[test]
    fn case_1() {
        assert_eq!(max_profit(vec![7, 1, 5, 3, 6, 4]), 5);
    }
}
