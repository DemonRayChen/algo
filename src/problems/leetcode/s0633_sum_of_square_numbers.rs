//! # 0633. Sum of Square Numbers
//! 来源: LeetCode | 链接: https://leetcode.com/problems/sum-of-square-numbers/description/
//! 难度: Medium ｜ 标签: Binary Search, Two Pointer
//! 归属: Quest · Binary Search - Q3 | Date: 2026-12-08

pub struct Solution;

impl Solution {
    pub fn judge_squre_sum(c: i32) -> bool {
        // 双指针遍历
        // use std::cmp::Ordering::{Equal, Greater, Less};
        // let c = c as i64;
        // let mut r = c.isqrt();
        // if r * r == c {
        //     return true;
        // }
        // let mut l = 0;
        // while l <= r {
        //     let sum = l * l + r * r;
        //     match sum.cmp(&c) {
        //         Equal => return true,
        //         Greater => r -= 1,
        //         Less => l += 1,
        //     }
        // }
        // false

        // binary search
        let max = c.isqrt(); // b 的上界，≤ 46340
        let mut a = 0;
        while a <= max {
            let remaining = c - a * a; // b² 的目标值
            // 在 [0, max] 内二分查找 b，使得 b * b == remaining
            let mut lo = 0;
            let mut hi = max;
            while lo <= hi {
                let mid = lo + (hi - lo) / 2;
                let sq = mid * mid; // 不会溢出：mid ≤ 46340
                if sq == remaining {
                    return true;
                } else if sq < remaining {
                    lo = mid + 1;
                } else {
                    hi = mid - 1;
                }
            }
            a += 1;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert!(Solution::judge_squre_sum(5));
    }
    #[test]
    fn test2() {
        assert!(!Solution::judge_squre_sum(3));
    }
    #[test]
    fn test3() {
        assert!(Solution::judge_squre_sum(2147483600));
    }
    #[test]
    fn test4() {
        assert!(Solution::judge_squre_sum(4));
    }
    #[test]
    fn test5() {
        assert!(!Solution::judge_squre_sum(2147483646));
    }
}
