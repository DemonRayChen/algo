//! # 1200. Minimum Absolute Difference
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-absolute-difference/description/
//! 难度: Easy ｜ 标签: Array, Sorting
//! 归属: Quest · Sorting - Q1 | Date: 2026-12-07

pub struct Solution;

impl Solution {
    pub fn minimum_absolute_difference(arr: Vec<i32>) -> Vec<Vec<i32>> {
        let mut arr = arr;
        arr.sort_unstable();
        // let mut min_diff = i32::MAX;
        // let n = arr.len();
        // for i in 1..n {
        //     min_diff = min_diff.min((arr[i] - arr[i - 1]).abs());
        // }
        // let mut ans = Vec::new();
        // for i in 1..n {
        //     if min_diff == (arr[i] - arr[i - 1]).abs() {
        //         ans.push(vec![arr[i - 1], arr[i]]);
        //     }
        // }
        // ans

        // 更 rust 的写法
        // let min_diff = arr.windows(2).map(|w| w[1] - w[0]).min().unwrap();
        // arr.windows(2)
        //     .filter(|w| w[1] - w[0] == min_diff)
        //     .map(|w| vec![w[0], w[1]])
        //     .collect()

        // 单趟遍历实现
        let mut min_diff = i32::MAX;
        let mut ans = Vec::new();

        for w in arr.windows(2) {
            let diff = w[1] - w[0];
            match diff.cmp(&min_diff) {
                std::cmp::Ordering::Less => {
                    min_diff = diff;
                    ans.clear();
                    ans.push(vec![w[0], w[1]]);
                }
                std::cmp::Ordering::Equal => {
                    ans.push(vec![w[0], w[1]]);
                }
                std::cmp::Ordering::Greater => {}
            };
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(
            Solution::minimum_absolute_difference(vec![4, 2, 1, 3]),
            vec![vec![1, 2], vec![2, 3], vec![3, 4]]
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::minimum_absolute_difference(vec![1, 3, 6, 10, 15]),
            vec![vec![1, 3]]
        );
    }
    #[test]
    fn test3() {
        assert_eq!(
            Solution::minimum_absolute_difference(vec![3, 8, -10, 23, 19, -4, -14, 27]),
            vec![vec![-14, -10], vec![19, 23], vec![23, 27]]
        );
    }
}
