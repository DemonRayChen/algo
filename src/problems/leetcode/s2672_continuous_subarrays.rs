//! # 2672. Continuous Subarrays
//! 来源: LeetCode | 链接: https://leetcode.com/problems/continuous-subarrays/description/
//! 难度: Medium ｜ 标签: Array, Queue, Sliding Window, Heap(Priority Queue), Ordered Set, Monotonic Queue
//! 归属: Quest · ds quiz - Q2 | Date: 2026-12-05

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn continuous_subarrays(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut ans: i64 = 0;
        let mut slow: usize = 0; // 慢指针, 窗口左边界 

        let mut max_q: VecDeque<usize> = VecDeque::new();
        let mut min_q: VecDeque<usize> = VecDeque::new();

        for fast in 0..n {
            while let Some(&b) = max_q.back() {
                if nums[b] <= nums[fast] {
                    max_q.pop_back();
                } else {
                    break;
                }
            }
            max_q.push_back(fast);

            while let Some(&b) = min_q.back() {
                if nums[b] >= nums[fast] {
                    min_q.pop_back();
                } else {
                    break;
                }
            }
            min_q.push_back(fast);

            while nums[*max_q.front().unwrap()] - nums[*min_q.front().unwrap()] > 2 {
                slow += 1;
                if *max_q.front().unwrap() < slow {
                    max_q.pop_front();
                }
                if *min_q.front().unwrap() < slow {
                    min_q.pop_front();
                }
            }

            let count = (fast - slow + 1) as i64;
            ans += count;
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::continuous_subarrays(vec![5, 4, 2, 4]), 8_i64);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::continuous_subarrays(vec![1, 2, 3]), 6_i64);
    }
}
