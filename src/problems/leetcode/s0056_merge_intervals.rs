//! # 0056. Merge Intervals
//! 来源: LeetCode | 链接: https://leetcode.com/problems/merge-intervals/description/
//! 难度: Medium ｜ 标签: Array, Sorting
//! 归属: Quest · Sorting - Q3 | Date: 2026-12-07

pub struct Solution;

impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut intervals = intervals;
        intervals.sort_by(|a, b| a[0].cmp(&b[0]).then(b[1].cmp(&a[1])));
        let mut ans: Vec<Vec<i32>> = Vec::new();
        for item in &intervals {
            if let Some(top) = ans.pop() {
                if top[1] >= item[0] {
                    if top[1] < item[1] {
                        ans.push(vec![top[0], item[1]]);
                    } else {
                        ans.push(vec![top[0], top[1]])
                    }
                } else {
                    ans.push(top);
                    ans.push(vec![item[0], item[1]]);
                }
            } else {
                ans.push(vec![item[0], item[1]]);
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
        assert_eq!(
            Solution::merge(vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]]),
            vec![vec![1, 6], vec![8, 10], vec![15, 18]]
        );
    }
    fn test2() {
        assert_eq!(
            Solution::merge(vec![vec![1, 4], vec![4, 5]]),
            vec![vec![1, 5]]
        );
    }
    fn test3() {
        assert_eq!(
            Solution::merge(vec![vec![4, 7], vec![1, 4]]),
            vec![vec![1, 7]]
        );
    }
}
