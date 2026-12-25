//! # 2685. Count the Number of Complete Components
//! 来源: LeetCode | 链接: https://leetcode.com/problems/count-the-number-of-complete-components/description/
//! 难度: Medium ｜ 标签: DFS
//! 归属: Quest · DFS - Q4 | Date: 2026-12-28

use std::collections::{HashMap, HashSet};

pub struct Solution;

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    pub fn union(&mut self, x: usize, y: usize) {
        let (rx, ry) = (self.find(x), self.find(y));
        if rx != ry {
            self.parent[rx] = ry;
        }
    }
}

impl Solution {
    pub fn count_complete_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        // 并查集
        // let n = n as usize;
        // let mut parent: Vec<usize> = (0..n).collect();
        //
        // fn find(x: usize, parent: &mut Vec<usize>) -> usize {
        //     if parent[x] != x {
        //         parent[x] = find(parent[x], parent);
        //     }
        //     parent[x]
        // }
        // let mut set: HashSet<(usize, usize)> = HashSet::new();
        //
        // for e in &edges {
        //     let (u, v) = (e[0] as usize, e[1] as usize);
        //     let (ru, rv) = (find(u, &mut parent), find(v, &mut parent));
        //     set.insert((u, v));
        //     if ru != rv {
        //         parent[ru] = rv;
        //     }
        // }
        //
        // let mut map: HashMap<usize, Vec<usize>> = HashMap::new();
        // for i in 0..n {
        //     let key = find(i, &mut parent);
        //     map.entry(key).or_default().push(i);
        // }
        // let mut ans = map.len();
        //
        // for arr in map.values() {
        //     if arr.len() > 1 {
        //         let mut flag = false;
        //         for i in 0..arr.len() {
        //             for j in (i + 1)..arr.len() {
        //                 if !set.contains(&(arr[i], arr[j])) && !set.contains(&(arr[j], arr[i])) {
        //                     flag = true;
        //                 }
        //             }
        //         }
        //         if flag {
        //             ans -= 1;
        //         }
        //     }
        // }
        //
        // ans as i32

        // 优化并查集
        // let n = n as usize;
        // let mut uf = UnionFind::new(n);
        //
        // for e in &edges {
        //     uf.union(e[0] as usize, e[1] as usize);
        // }
        //
        // let mut stats: HashMap<usize, (usize, usize)> = HashMap::new();
        //
        // for i in 0..n {
        //     stats.entry(uf.find(i)).or_default().0 += 1;
        // }
        // for e in &edges {
        //     stats.entry(uf.find(e[0] as usize)).or_default().1 += 1;
        // }
        //
        // stats
        //     .values()
        //     .filter(|(v, e)| *e == v * (v - 1) / 2)
        //     .count() as i32

        // DFS
        let n = n as usize;
        let mut graph = vec![Vec::new(); n];
        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            graph[u].push(v);
            graph[v].push(u);
        }

        let mut visited = vec![false; n];
        let mut ans = 0;

        for start in 0..n {
            if visited[start] {
                continue;
            }

            let mut stack = vec![start];
            visited[start] = true;
            let mut vertices = 0_usize;
            let mut degree_sum = 0_usize;

            while let Some(u) = stack.pop() {
                vertices += 1;
                degree_sum += graph[u].len();
                for &v in &graph[u] {
                    if !visited[v] {
                        visited[v] = true;
                        stack.push(v);
                    }
                }
            }

            if degree_sum / 2 == vertices * (vertices - 1) / 2 {
                ans += 1;
            }
        }

        ans
    }
}
