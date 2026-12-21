//! # 0077. Combinations
//! 来源: LeetCode | 链接: https://leetcode.com/problems/combinations/description/
//! 难度: Medium ｜ 标签: Backtracking
//! 归属: Quest · Backtracking - Q1 | Date: 2026-12-21

pub struct Solution;

impl Solution {
    pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
        let mut ans: Vec<Vec<i32>> = Vec::new();
        let mut item: Vec<i32> = Vec::new();
        let size = k as usize;

        Solution::backtracking(&mut ans, &mut item, 1, size, n);

        ans
    }

    pub fn backtracking(
        ans: &mut Vec<Vec<i32>>,
        item: &mut Vec<i32>,
        cur: i32,
        size: usize,
        end: i32,
    ) {
        if item.len() == size {
            ans.push(item.clone());
            return;
        }
        if (end - cur + 1) < (size - item.len()) as i32 {
            return;
        }

        // item.push(cur);
        // Solution::backtracking(ans, item, cur + 1, size, end);
        // item.pop();
        // Solution::backtracking(ans, item, cur + 1, size, end);

        for i in cur..=end {
            if (end - i + 1) < (size - item.len()) as i32 {
                break;
            }
            item.push(i);
            Self::backtracking(ans, item, i + 1, size, end);
            item.pop();
        }
    }
}
