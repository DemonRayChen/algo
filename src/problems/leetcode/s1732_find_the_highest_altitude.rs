//! # 1732. Find the Highest Altitude
//! 来源: LeetCode | 链接: https://leetcode.com/problems/find-the-highest-altitude/description/
//! 难度: Easy ｜ 标签: Array, Prefix Sum
//! 归属: Quest · Array - Q3 | Date: 2026-12-04

pub struct Solution;

impl Solution {
    pub fn largest_altitude(gain: Vec<i32>) -> i32 {
        let mut sum = 0;
        let mut ans = 0;
        for &num in &gain {
            sum += num;
            if sum > ans {
                ans = sum;
            }
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::largest_altitude(vec![-5, 1, 5, 0, -7]), 1);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::largest_altitude(vec![-4, -3, -2, -1, 4, 3, 2]), 0);
    }
}
