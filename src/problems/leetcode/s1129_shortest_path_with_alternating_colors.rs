//! # 1129. Shortest Path with Alternating Colors
//! 来源: LeetCode | 链接: https://leetcode.com/problems/shortest-path-with-alternating-colors/description/
//! 难度: Medium ｜ 标签: BFS
//! 归属: Quest · BFS - Q3 | Date: 2026-12-28

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn shortest_alternating_paths(
        n: i32,
        red_edges: Vec<Vec<i32>>,
        blue_edges: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let n = n as usize;
        let mut visited = vec![vec![false; 2]; n];
        let mut red_graph = vec![Vec::new(); n];
        let mut blue_graph = vec![Vec::new(); n];
        for red_e in &red_edges {
            let (u, v) = (red_e[0] as usize, red_e[1] as usize);
            red_graph[u].push(v);
        }
        for blue_e in &blue_edges {
            let (u, v) = (blue_e[0] as usize, blue_e[1] as usize);
            blue_graph[u].push(v);
        }

        let mut queue: VecDeque<(usize, usize, i32)> = VecDeque::new();

        visited[0][0] = true;
        visited[0][1] = true;
        queue.push_back((0, 0, 0));
        queue.push_back((0, 1, 0));

        let mut ans = vec![-1; n];

        while let Some((node, color, length)) = queue.pop_front() {
            if ans[node] == -1 {
                ans[node] = length;
            } else {
                ans[node] = ans[node].min(length);
            }
            visited[node][color] = true;

            if color == 0 {
                for &blue_v in &blue_graph[node] {
                    if visited[blue_v][1] {
                        continue;
                    }
                    queue.push_back((blue_v, 1, length + 1));
                }
            } else {
                for &red_v in &red_graph[node] {
                    if visited[red_v][0] {
                        continue;
                    }
                    queue.push_back((red_v, 0, length + 1));
                }
            }
        }

        ans
    }
}
