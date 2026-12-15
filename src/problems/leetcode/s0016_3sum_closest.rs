//! # 0016. 3Sum Closest
//! 来源: LeetCode | 链接: https://leetcode.com/problems/3sum-closest/description/
//! 难度: Medium ｜ 标签: Two Pointer
//! 归属: Quest · Two Pointer - Q2 | Date: 2026-12-15

pub struct Solution;
impl Solution {
    pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
        let mut nums = nums;
        nums.sort_unstable();
        let mut best = nums[0] + nums[1] + nums[2];

        for i in 0..nums.len() - 2 {
            let (mut l, mut r) = (i + 1, nums.len() - 1);
            while l < r {
                let s = nums[i] + nums[l] + nums[r];
                if i32::abs(s - target) < i32::abs(best - target) {
                    best = s;
                    if best == target {
                        return best;
                    }
                }
                if s < target {
                    l += 1;
                } else {
                    r -= 1;
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::three_sum_closest(vec![-1, 2, 1, -4], 1), 2);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::three_sum_closest(vec![0, 0, 0], 1), 0);
    }
}
