use core::num;
use std::{collections::HashMap, hash::Hash};

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
        let n = nums.len() as i32;
        1 + (n - 1) / 2
    }

    pub fn count_pairs(nums: Vec<i32>, d: i32) -> i64 {
        use std::collections::HashMap;
        let mut ans = 0_i64;
        let mut nums = nums;
        nums = nums
            .iter_mut()
            .map(|a| {
                let mut t = *a;
                let mut sum = 0;
                while t > 0 {
                    sum += t % 10;
                    t /= 10;
                }
                sum
            })
            .collect();
        let diff = d as usize;
        let mut groups: HashMap<i32, Vec<usize>> = HashMap::new();
        for (i, &x) in nums.iter().enumerate() {
            groups.entry(x).or_default().push(i);
        }

        for idx in groups.values() {
            let m = idx.len() as i64;
            let total = m * (m - 1) / 2;

            let mut bad = 0;
            let mut r = 0_usize;
            for l in 0..idx.len() {
                while r < idx.len() && idx[r] - idx[l] < diff {
                    r += 1;
                }
                bad += (r - l - 1) as i64;
            }
            ans += total - bad;
        }

        ans
    }
}

fn main() {
    let res = Solution::count_pairs(vec![13, 23, 5, 31], 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(Solution::longest_good_subsequence(vec![5, 20, 11]), 2);
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::longest_good_subsequence(vec![12, 5, 10, 13, 15, 6]),
            3
        );
    }

    #[test]
    fn test3() {
        assert_eq!(Solution::count_pairs(vec![12, 21, 30, 3], 1), 6_i64);
    }
    #[test]
    fn test4() {
        assert_eq!(Solution::count_pairs(vec![13, 23, 5, 31], 2), 1_i64);
    }
    #[test]
    fn test5() {
        assert_eq!(Solution::count_pairs(vec![5], 1), 0_i64);
    }
    #[test]
    fn test6() {
        assert_eq!(
            Solution::count_pairs(vec![412361, 999199879, 999199996, 607299, 848889799], 2),
            2_i64
        );
    }
}
