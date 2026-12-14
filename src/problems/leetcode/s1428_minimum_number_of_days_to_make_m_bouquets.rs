//! # 1428. Minimum Number of Days to Make m Bouquets
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-number-of-days-to-make-m-bouquets/
//! 难度: Medium ｜ 标签: Array, Binary Search
//! 归属: Quest · Sorting Quiz2 - Q1 | Date: 2026-12-14

pub struct Solution;
impl Solution {
    pub fn min_days(bloom_day: Vec<i32>, m: i32, k: i32) -> i32 {
        let n = bloom_day.len() as i64;
        let (m, k) = (m as i64, k as i64);

        if m * k > n {
            return -1;
        }

        let can_make = |days: i32| -> bool {
            let mut bouquets = 0_i64;
            let mut streak = 0_i64;
            for &d in &bloom_day {
                if d <= days {
                    streak += 1;
                    if streak == k {
                        bouquets += 1;
                        streak = 0;
                    }
                } else {
                    streak = 0;
                }
                if bouquets >= m {
                    return true;
                }
            }
            bouquets >= m
        };

        let (mut lo, mut hi) = (
            *bloom_day.iter().min().unwrap(),
            *bloom_day.iter().max().unwrap(),
        );

        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if can_make(mid) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo
    }
}
