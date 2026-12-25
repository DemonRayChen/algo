//! # 1971. Find if Path Exists in Graph
//! 来源: LeetCode | 链接: https://leetcode.com/problems/find-if-path-exists-in-graph/description/
//! 难度: Easy ｜ 标签: DFS
//! 归属: Quest · DFS - Q1 | Date: 2026-12-24

pub struct Solution;

impl Solution {
    pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
        let n = n as usize;
        let mut graph = vec![Vec::new(); n];
        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            graph[u].push(v);
            graph[v].push(u);
        }
        let mut visited = vec![false; n];

        let mut ans = false;
        visited[source as usize] = true;

        Self::dfs(
            &mut visited,
            &graph,
            source as usize,
            destination as usize,
            &mut ans,
        );

        ans
    }

    fn dfs(
        visited: &mut Vec<bool>,
        graph: &Vec<Vec<usize>>,
        cur: usize,
        destination: usize,
        ans: &mut bool,
    ) {
        if cur == destination {
            *ans = true;
            return;
        }

        for &x in &graph[cur] {
            if visited[x] {
                continue;
            }

            visited[x] = true;
            Self::dfs(visited, graph, x, destination, ans);
        }
    }
}
