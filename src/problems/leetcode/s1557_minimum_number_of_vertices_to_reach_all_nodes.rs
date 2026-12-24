//! # 1557. Minimum Number of Vertices to Reach All Nodes
//! 来源: LeetCode | 链接: https://leetcode.com/problems/minimum-number-of-vertices-to-reach-all-nodes/description/
//! 难度: Medium ｜ 标签: Graph
//! 归属: Quest · Graph - Q1 | Date: 2026-12-24

pub struct Solution;

impl Solution {
    pub fn find_smallest_set_of_vertices(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        // let mut ans = (0..n).collect::<Vec<i32>>();
        //
        // use std::collections::HashSet;
        // let mut end_set = HashSet::new();
        //
        // for edge in &edges {
        //     end_set.insert(edge[1]);
        // }
        //
        // ans.retain(|x| !end_set.contains(x));

        let n = n as usize;
        let mut ans = Vec::new();
        let mut flags = vec![true; n];

        for i in 0..edges.len() {
            flags[edges[i][1] as usize] = false;
        }

        for (i, &flag) in flags.iter().enumerate() {
            if flag {
                ans.push(i as i32);
            }
        }

        ans
    }
}
