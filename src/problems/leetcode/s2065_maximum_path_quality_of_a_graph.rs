//! # 2508. Add Edges to Make Degrees of All Nodes Even
//! 来源: LeetCode | 链接: https://leetcode.com/problems/add-edges-to-make-degrees-of-all-nodes-even/description/
//! 难度: Hard ｜ 标签: Graph
//! 归属: Quest · Graph - Q3 | Date: 2026-12-24

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn maximal_path_quality(values: Vec<i32>, edges: Vec<Vec<i32>>, max_time: i32) -> i32 {
        let n = values.len();
        let mut visited: Vec<i32> = vec![0; n];
        let mut degree: HashMap<(usize, usize), i32> = HashMap::new();
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];

        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            adj[u].push(v);
            adj[v].push(u);
            degree.insert((u, v), e[2]);
            degree.insert((v, u), e[2]);
        }

        for i in 0..adj.len() {
            adj[i].sort_unstable();
        }

        let mut ans = 0;
        visited[0] = 1;

        Self::dfs(
            &mut visited,
            &values,
            &adj,
            &degree,
            0,
            &mut ans,
            values[0],
            max_time,
        );

        ans
    }

    fn dfs(
        visited: &mut Vec<i32>,
        nodes: &Vec<i32>,
        adj: &Vec<Vec<usize>>,
        degree: &HashMap<(usize, usize), i32>,
        cur: usize,
        ans: &mut i32,
        sum: i32,
        time: i32,
    ) {
        if cur == 0 && sum > *ans {
            *ans = sum;
        }

        for &i in &adj[cur] {
            let &d = degree.get(&(cur, i)).unwrap();
            if d > time {
                continue;
            }

            let add = if visited[i] == 0 { nodes[i] } else { 0 };
            visited[i] += 1;
            Self::dfs(visited, nodes, adj, degree, i, ans, sum + add, time - d);
            visited[i] -= 1;
        }
    }
}
