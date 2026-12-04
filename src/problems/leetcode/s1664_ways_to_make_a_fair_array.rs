//! # 1664. Ways to Make a Fair Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/ways-to-make-a-fair-array/description/
//! 难度: Medium ｜ 标签: Array, Prefix Sum
//! 归属: Quest · Prefix Sum - Q3 | Date: 2026-12-04

pub struct Solution;

impl Solution {
    pub fn ways_to_make_a_fair_array(nums: Vec<i32>) -> i32 {
        let mut left = [0; 2];
        let mut right = [0; 2];

        let mut ans = 0;
        for (i, &num) in nums.iter().enumerate() {
            right[i % 2] += num;
        }

        for (i, &num) in nums.iter().enumerate() {
            right[i % 2] -= num;
            if left[0] + right[1] == left[1] + right[0] {
                ans += 1;
            }
            left[i % 2] += num;
        }

        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(Solution::ways_to_make_a_fair_array(vec![2, 1, 6, 4]), 1);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::ways_to_make_a_fair_array(vec![1, 1, 1]), 3);
    }
    #[test]
    fn test3() {
        assert_eq!(Solution::ways_to_make_a_fair_array(vec![1, 2, 3]), 0);
    }
}
