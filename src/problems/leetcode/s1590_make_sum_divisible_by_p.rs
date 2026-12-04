//! # 1733. Make Sum Divisible by P
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-number-of-people-to-teach/description/
//! 难度: Medium ｜ 标签: Array, Hash Table, Prefix Sum
//! 归属: Quest · Prefix Sum - Q2 | Date: 2026-12-04

pub struct Solution;

impl Solution {
    pub fn min_subarray(nums: Vec<i32>, p: i32) -> i32 {
        let n = nums.len() as i32;

        // let mut total = 0;
        // for &num in &nums {
        //     total = (num % p + total) % p;
        // }
        let total = nums.iter().fold(0, |acc, &num| (num % p + acc) % p);
        if total == 0 {
            return 0;
        }

        use std::collections::HashMap;
        let mut last_seen: HashMap<i32, i32> = HashMap::new();
        last_seen.insert(0, -1);

        let mut prefix: i32 = 0;
        let mut result: i32 = n;

        for (i, &num) in nums.iter().enumerate() {
            let i = i as i32;
            prefix = (prefix + num % p) % p;

            let target = ((prefix - total) % p + p) % p;

            if let Some(&j) = last_seen.get(&target) {
                result = result.min(i - j);
            }

            last_seen.insert(prefix, i);
        }

        if result == n { -1 } else { result }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::min_subarray(vec![3, 1, 4, 2], 6), 1);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::min_subarray(vec![6, 3, 5, 2], 9), 2);
    }

    #[test]
    fn test3() {
        assert_eq!(Solution::min_subarray(vec![1, 2, 3], 3), 0);
    }
}
