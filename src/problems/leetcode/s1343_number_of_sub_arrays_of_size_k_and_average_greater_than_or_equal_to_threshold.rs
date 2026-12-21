//! # 1343. Number of Sub-arrays of Size K and Average Greater than or Equal to Threshold
//! 来源: LeetCode | 链接: https://leetcode.com/problems/number-of-sub-arrays-of-size-k-and-average-greater-than-or-equal-to-threshold/description/
//! 难度: Medium ｜ 标签: Array, Sliding Window
//! 归属: Quest · Recursion Quiz1 - Q1 | Date: 2026-12-21

pub struct Solution;

impl Solution {
    pub fn num_of_subarrays(arr: Vec<i32>, k: i32, threshold: i32) -> i32 {
        let mut sum = 0;
        let mut cnt = 0;
        let k = k as usize;
        for i in 0..k {
            sum += arr[i];
        }
        if sum / k as i32 >= threshold {
            cnt += 1;
        }
        let mut l = 0;
        let mut r = k;
        while r < arr.len() {
            sum += arr[r];
            sum -= arr[l];
            l += 1;
            r += 1;
            if sum / k as i32 >= threshold {
                cnt += 1;
            }
        }
        cnt
    }
}
