//! # 0852. Peak Index in a Mountain Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/peak-index-in-a-mountain-array/description/
//! 难度: Easy ｜ 标签: Array, Binary Search, Ternary Search
//! 归属: Quest · Binary Search - Q2 | Date: 2026-12-08

pub struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut l = 0_usize;
        let mut r = nums.len() - 1;
        loop {
            let mid = (l + r) / 2;
            if nums[mid] == target {
                return mid as i32;
            } else if nums[mid] < target {
                l = mid + 1;
            } else {
                if mid > 0 {
                    r = mid - 1;
                } else {
                    break;
                }
            }

            if l >= r {
                break;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::search(vec![-1, 0, 3, 5, 9, 12], 9), 4);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::search(vec![-1, 0, 3, 5, 9, 12], 2), -1);
    }
}
