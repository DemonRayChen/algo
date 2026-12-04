//! # 0001. Two Sum
//! 来源: LeetCode | 链接: https://leetcode.com/problems/two-sum/description/
//! 难度: Easy ｜ 标签: Array Hash Table
//! 归属: Quest · Hash - Q1 | Date: 2026-12--04

pub struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        use std::collections::HashMap;

        let mut map: HashMap<i32, i32> = HashMap::new();

        let mut ans: Vec<i32> = Vec::with_capacity(2);
        for (i, &num) in nums.iter().enumerate() {
            let m = target - num;
            if let Some(&idx) = map.get(&m) {
                ans.push(idx);
                ans.push(i as i32);
                return ans;
            }
            map.entry(num).or_insert(i as i32);
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
    }

    #[test]
    fn test3() {
        assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
    }
}
