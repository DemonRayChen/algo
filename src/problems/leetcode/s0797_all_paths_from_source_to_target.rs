//! # 0797. All Paths From Source to Target
//! 来源: LeetCode | 链接: https://leetcode.com/problems/all-paths-from-source-to-target/description/
//! 难度: Medium ｜ 标签: recursion
//! 归属: Quest · Recursion Quiz2 - Q2 | Date: 2026-12-22

pub struct Solution;

impl Solution {
    pub fn all_paths_source_target(graph: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut ans: Vec<Vec<i32>> = Vec::new();
        let mut path = Vec::new();

        Self::dfs(&graph, 0, &mut path, &mut ans);

        ans
    }

    pub fn dfs(map: &Vec<Vec<i32>>, cur: i32, path: &mut Vec<i32>, ans: &mut Vec<Vec<i32>>) {
        path.push(cur);

        if cur as usize == map.len() - 1 {
            ans.push(path.clone());
        } else {
            for &x in &map[cur as usize] {
                Self::dfs(map, x, path, ans);
            }
        }

        path.pop();
    }
}
