//! # 1887.Reduction Operations to Make the Array Elements Equal
//! 来源: LeetCode | 链接: https://leetcode.com/problems/reduction-operations-to-make-the-array-elements-equal/description/
//! 难度: Medium ｜ 标签: Array, Sorting
//! 归属: Quest · Sorting - Q2 | Date: 2026-12-07

pub struct Solution;

impl Solution {
    pub fn reduction_operations(nums: Vec<i32>) -> i32 {
        let mut nums = nums;
        nums.sort_unstable();

        // let n = nums.len();
        // let mut ans = 0;
        // for i in 1..n {
        //     if nums[i] > nums[i - 1] {
        //         ans += (n - i) as i32;
        //     }
        // }
        // ans

        // let mut up = 0;
        // let mut ans = 0;
        // for w in nums.windows(2) {
        //     if w[1] > w[0] {
        //         up += 1;
        //     }
        //     ans += up;
        // }
        // ans

        // let n = nums.len();
        // (1..n)
        //     .filter(|&i| nums[i] > nums[i - 1])
        //     .map(|i| (n - i) as i32)
        //     .sum()

        nums.windows(2)
            .fold((0, 0), |(ans, up), w| {
                let up = up + (w[1] > w[0]) as i32;
                (ans + up, up)
            })
            .0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::reduction_operations(vec![5, 1, 3]), 3);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::reduction_operations(vec![1, 1, 1]), 0);
    }
    #[test]
    fn test3() {
        assert_eq!(Solution::reduction_operations(vec![1, 1, 2, 2, 3]), 4);
    }
}
