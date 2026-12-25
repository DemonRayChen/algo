//! # 2492. Minimum Score of a Path Between Two Cities
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-score-of-a-path-between-two-cities/description/
//! 难度: Medium ｜ 标签: DFS
//! 归属: Quest · DFS - Q3 | Date: 2026-12-28

pub struct Solution;

impl Solution {
    pub fn min_score(n: i32, roads: Vec<Vec<i32>>) -> i32 {
        let n = n as usize;
        let mut map: Vec<Vec<(usize, i32)>> = vec![Vec::new(); n];
        for e in &roads {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2]);
            map[u - 1].push((v - 1, w));
            map[v - 1].push((u - 1, w));
        }
        let mut visited = vec![false; n];
        let mut stack = vec![0];
        visited[0] = true;
        let mut ans = i32::MAX;

        while let Some(u) = stack.pop() {
            for &(v, w) in &map[u] {
                ans = ans.min(w);
                if !visited[v] {
                    stack.push(v);
                    visited[v] = true;
                }
            }
        }

        ans
    }
}
