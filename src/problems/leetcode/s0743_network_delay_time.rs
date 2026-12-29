//! # 0743. Network Delay Time
//! 来源: LeetCode | 链接: https://leetcode.com/problems/network-delay-time/description/
//! 难度: Medium ｜ 标签: Shortest Path
//! 归属: Quest · Shortest Path - Q1 | Date: 2026-12-29

use std::{cmp::Reverse, collections::BinaryHeap};

pub struct Solution;

impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        // dijstra
        let n = n as usize;
        let k = k as usize;

        let mut graph: Vec<Vec<(usize, i32)>> = vec![Vec::new(); n + 1];
        for e in &times {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2]);
            graph[u].push((v, w));
        }

        let mut dist = vec![i32::MAX; n + 1];
        dist[k] = 0;

        // 小顶堆(距离, 节点),
        let mut heap: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();
        heap.push(Reverse((0, k)));

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }

            for &(v, w) in &graph[u] {
                let new_dist = d + w;
                if new_dist < dist[v] {
                    dist[v] = new_dist;
                    heap.push(Reverse((new_dist, v)));
                }
            }
        }

        let ans = dist[1..=n].iter().copied().max().unwrap();
        if ans == i32::MAX { -1 } else { ans }
    }
}
