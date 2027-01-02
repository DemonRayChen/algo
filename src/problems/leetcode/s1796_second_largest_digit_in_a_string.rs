//! # 1765. Second Largest Digit in  a String
//! 来源: LeetCode | 链接: https://leetcode.com/problems/second-largest-digit-in-a-string/description/
//! 难度: Easy ｜ 标签:
//! 归属: Daily | Date: 2027-01-02

pub struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let arr: Vec<i32> = s
            .chars()
            .filter(|&c| c.is_ascii_digit())
            .map(|c| c.to_digit(10).unwrap() as i32)
            .collect();

        let mut largest = -1;
        let mut second = -1;
        for &x in &arr {
            if second < x && x != largest {
                second = largest.min(x);
                largest = largest.max(x);
            }
        }

        second
    }
}
