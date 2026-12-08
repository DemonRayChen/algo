//! # 0033. Search in Rotated Sorted Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/search-in-rotated-sorted-array/description/
//! 难度: Medium ｜ 标签: Binary Search, Array,
//! 归属: Quest · Binary Search - Q | Date: 2026-12-08

pub struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut lo = 0i32;
        let mut hi = nums.len() as i32 - 1;

        while lo <= hi {
            let mid = lo + (hi - lo) / 2;

            if nums[mid as usize] == target {
                return mid;
            }

            // 左半边 [lo, mid] 是否有序？
            if nums[lo as usize] <= nums[mid as usize] {
                // 左半有序：target 是否在左半的范围内？
                if nums[lo as usize] <= target && target < nums[mid as usize] {
                    hi = mid - 1; // 往左找
                } else {
                    lo = mid + 1; // 往右找
                }
            } else {
                // 右半有序：target 是否在右半的范围内？
                if nums[mid as usize] < target && target <= nums[hi as usize] {
                    lo = mid + 1; // 往右找
                } else {
                    hi = mid - 1; // 往左找
                }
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
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    }
    #[test]
    fn test3() {
        assert_eq!(Solution::search(vec![1], 0), -1);
    }
}
