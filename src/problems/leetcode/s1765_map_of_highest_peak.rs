//! # 1765. Map of Highest Peak
//! 来源: LeetCode | 链接: https://leetcode.com/problems/map-of-highest-peak/description/
//! 难度: Medium ｜ 标签: BFS
//! 归属: Quest · BFS - Q1 | Date: 2026-12-28

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn highest_peak(is_water: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let row_cnt = is_water.len();
        let col_cnt = is_water[0].len();

        let mut res = vec![vec![0; col_cnt]; row_cnt];
        let mut visited = vec![vec![false; col_cnt]; row_cnt];
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        for (r, row) in is_water.iter().enumerate() {
            for (c, &val) in row.iter().enumerate() {
                if val == 1 {
                    queue.push_back((r, c));
                    visited[r][c] = true;
                }
            }
        }

        while let Some((r, c)) = queue.pop_front() {
            if r > 0 && !visited[r - 1][c] {
                res[r - 1][c] = res[r][c] + 1;
                queue.push_back((r - 1, c));
                visited[r - 1][c] = true;
            }
            if r < row_cnt - 1 && !visited[r + 1][c] {
                res[r + 1][c] = res[r][c] + 1;
                queue.push_back((r + 1, c));
                visited[r + 1][c] = true;
            }
            if c > 0 && !visited[r][c - 1] {
                res[r][c - 1] = res[r][c] + 1;
                queue.push_back((r, c - 1));
                visited[r][c - 1] = true;
            }
            if c < col_cnt - 1 && !visited[r][c + 1] {
                res[r][c + 1] = res[r][c] + 1;
                queue.push_back((r, c + 1));
                visited[r][c + 1] = true;
            }
        }
        res
    }
}
