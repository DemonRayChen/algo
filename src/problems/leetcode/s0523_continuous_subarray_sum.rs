//! # 0523. Continuous Subarray Sum
//! 来源: LeetCode | 链接: https://leetcode.com/problems/continuous-subarray-sum/description/
//! 难度: Medium ｜ 标签: Array, HashTable, Match, Prefix Sum
//! 归属: Quest · ds quiz - Q2 | Date: 2026-12-05

pub struct Solution;

impl Solution {
    pub fn check_subarray_sum(nums: Vec<i32>, k: i32) -> bool {
        use std::collections::HashMap;
        let k = k as i64;
        let mut map: HashMap<i64, i64> = HashMap::new();
        map.insert(0, -1);

        let mut pref: i64 = 0;
        for (i, &x) in nums.iter().enumerate() {
            pref = (pref + (x as i64 % k) + k) % k;

            if let Some(&j) = map.get(&pref) {
                if i as i64 - j >= 2 {
                    return true;
                }
            } else {
                map.insert(pref, i as i64);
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
        assert!(Solution::check_subarray_sum(vec![23, 2, 4, 6, 7], 6));
    }
    #[test]
    fn test2() {
        assert!(Solution::check_subarray_sum(vec![23, 2, 6, 4, 7], 6));
    }
    #[test]
    fn test3() {
        assert!(!Solution::check_subarray_sum(vec![23, 2, 6, 4, 7], 13));
    }
}
