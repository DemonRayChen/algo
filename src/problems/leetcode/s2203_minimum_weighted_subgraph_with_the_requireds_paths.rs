//! # 2203. Minimum Weighted Subgraph With the Required Paths
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-weighted-subgraph-with-the-required-paths/description/
//! 难度: Hard | 标签: Shortest Path
//! 归属: Quest · Shortest Path - Q2 | Date: 2026-12-30

use std::{cmp::Reverse, collections::BinaryHeap, vec};
const INF: i64 = i64::MAX / 3;

pub struct Solution;
impl Solution {
    pub fn dijkstra(graph: &[Vec<(usize, i64)>], start: usize) -> Vec<i64> {
        let n = graph.len();
        let mut dist = vec![INF; n];
        let mut heap: BinaryHeap<(Reverse<i64>, usize)> = BinaryHeap::new();

        dist[start] = 0;
        heap.push((Reverse(0), start));

        while let Some((Reverse(d), u)) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            for &(v, w) in &graph[u] {
                let nd = d + w;
                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push((Reverse(nd), v));
                }
            }
        }

        dist
    }

    pub fn minimum_weight(n: i32, edges: Vec<Vec<i32>>, src1: i32, src2: i32, dest: i32) -> i64 {
        let n = n as usize;
        let src1 = src1 as usize;
        let src2 = src2 as usize;
        let dest = dest as usize;

        // 1. 构图原图 g 与 返图rg；
        let mut g: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
        let mut rg: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
        for e in edges {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2] as i64);
            g[u].push((v, w));
            rg[v].push((u, w));
        }

        // 2. 三次Dijkstra
        let dist1 = Self::dijkstra(&g, src1);
        let dist2 = Self::dijkstra(&g, src2);
        let dist3 = Self::dijkstra(&rg, dest);

        // 3. 枚举交汇点的最小值
        let mut ans = INF;
        for i in 0..n {
            if dist1[i] < INF && dist2[i] < INF && dist3[i] < INF {
                let total = dist1[i] + dist2[i] + dist3[i];
                if total < ans {
                    ans = total;
                }
            }
        }

        if ans == INF { -1 } else { ans }
    }
}
