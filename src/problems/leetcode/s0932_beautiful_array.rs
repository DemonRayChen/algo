//! # 0932. Beautiful Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/beautiful-array/description/
//! 难度: Medium ｜ 标签: Array, Math, Divide and Conquer
//! 归属: Quest · Divide and Conquer - Q1 | Date: 2026-12-13

pub struct Solution;

impl Solution {
    pub fn beautiful_array(n: i32) -> Vec<i32> {
        let mut res = vec![1];
        while res.len() < n as usize {
            let mut tmp = Vec::with_capacity(res.len() * 2);
            for &x in &res {
                tmp.push(x * 2 - 1);
            }
            for &x in &res {
                tmp.push(x * 2);
            }
            res = tmp;
        }
        let mut ans = Vec::with_capacity(n as usize);
        for &x in &res {
            if x <= n {
                ans.push(x);
            }
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(Solution::beautiful_array(4), vec![1, 3, 2, 4]);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::beautiful_array(5), vec![1, 5, 3, 2, 4]);
    }
}
