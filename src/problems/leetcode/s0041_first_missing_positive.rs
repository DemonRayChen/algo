//! # 0041. First Missing Positive
//! 来源: LeetCode | 链接: https://leetcode.com/problems/first-missing-positive/description/
//! 难度: Hard ｜ 标签: Hash Table, Array
//! 归属: Quest · Hash - Q3 | Date: 2026-12--04

pub struct Solution;

impl Solution {
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        let len = nums.len();
        let mut nums = nums;
        for i in 0..len {
            while (1..=len as i32).contains(&nums[i]) && nums[(nums[i] - 1) as usize] != nums[i] {
                let correct = (nums[i] - 1) as usize;
                nums.swap(i, correct);
            }
        }
        for (i, &num) in nums.iter().enumerate() {
            if num != i as i32 + 1 {
                return i as i32 + 1;
            }
        }
        len as i32 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 0]), 3);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::first_missing_positive(vec![3, 4, -1, 1]), 2);
    }

    #[test]
    fn test3() {
        assert_eq!(Solution::first_missing_positive(vec![7, 8, 9, 11, 12]), 1);
    }
}
