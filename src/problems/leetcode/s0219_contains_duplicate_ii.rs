//! # 0219. Contains Duplicate II
//! 来源: LeetCode | 链接: https://leetcode.com/problems/3sum-closest/description/
//! 难度: Easy ｜ 标签: Sliding Window
//! 归属: Quest · Sliding Window - Q1 | Date: 2026-12-15

pub struct Solution;
impl Solution {
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        // O(nk)
        // let n = nums.len();
        // let k = k as usize;
        // for i in 0..n {
        //     let end = (i + 1 + k).min(n);
        //     for r in (i + 1)..end {
        //         if nums[i] == nums[r] {
        //             return true;
        //         }
        //     }
        // }
        // false

        use std::collections::HashSet;
        let k = k as usize;
        let mut window = HashSet::new();

        for (i, &num) in nums.iter().enumerate() {
            if !window.insert(num) {
                return true;
            }
            if window.len() > k {
                window.remove(&nums[i - k]);
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert!(Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 3));
    }
    #[test]
    fn test2() {
        assert!(Solution::contains_nearby_duplicate(vec![1, 0, 1, 1], 1));
    }
    #[test]
    fn test3() {
        assert!(!Solution::contains_nearby_duplicate(
            vec![1, 2, 3, 1, 2, 3],
            2
        ));
    }
}
