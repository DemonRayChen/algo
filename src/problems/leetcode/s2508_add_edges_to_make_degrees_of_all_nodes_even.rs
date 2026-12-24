//! # 2508. Add Edges to Make Degrees of All Nodes Even
//! 来源: LeetCode | 链接: https://leetcode.com/problems/add-edges-to-make-degrees-of-all-nodes-even/description/
//! 难度: Hard ｜ 标签: Graph
//! 归属: Quest · Graph - Q2 | Date: 2026-12-24

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    pub fn is_possible(n: i32, edges: Vec<Vec<i32>>) -> bool {
        let n = n as usize;

        // 1. 建图,统计 degree
        let mut degree = vec![0usize; n + 1];
        let mut adj: Vec<HashSet<usize>> = vec![HashSet::new(); n + 1];

        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            degree[u] += 1;
            degree[v] += 1;
            adj[u].insert(v);
            adj[v].insert(u);
        }

        // 找出所有奇数点
        let odd: Vec<usize> = (1..=n).filter(|&x| degree[x] % 2 == 1).collect();

        match odd.len() {
            0 => true,
            2 => {
                let (u, v) = (odd[0], odd[1]);
                if !adj[u].contains(&v) {
                    return true;
                }
                (1..=n).any(|x| x != u && x != v && !adj[u].contains(&x) && !adj[v].contains(&x))
            }
            4 => {
                let [a, b, c, d] = [odd[0], odd[1], odd[2], odd[3]];
                let no_edge = |x: usize, y: usize| !adj[x].contains(&y);
                (no_edge(a, b) && no_edge(c, d))
                    || (no_edge(a, c) && no_edge(b, d))
                    || (no_edge(a, d) && no_edge(b, c))
            }
            _ => false,
        }
    }
}
