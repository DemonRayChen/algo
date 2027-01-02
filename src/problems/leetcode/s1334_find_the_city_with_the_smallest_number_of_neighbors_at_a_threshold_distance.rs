//! # 1334. Find the City With the Smallest Number of Neighbors at a Threshold Distance
//! 来源: LeetCode | 链接: https://leetcode.com/problems/find-the-city-with-the-smallest-number-of-neighbors-at-a-threshold-distance/description/
//! 难度: Easy ｜ 标签: Shortest Path, Graph
//! 归属: Quest · Shortest Path - Q4 | Date: 2027-01-02

pub struct Solution;

const INF: i64 = i64::MAX / 2;

impl Solution {
    pub fn find_the_city(n: i32, edges: Vec<Vec<i32>>, distance_threshold: i32) -> i32 {
        let edges = edges
            .iter()
            .map(|edge| (edge[0] as usize, edge[1] as usize, edge[2] as i64))
            .collect::<Vec<(usize, usize, i64)>>();

        let dist = Self::floyd_warshall(n as usize, &edges);

        let mut max = usize::MAX;
        let mut ans = 0;
        for (i, ends) in dist.iter().enumerate() {
            let new = ends
                .iter()
                .filter(|&&x| x <= distance_threshold as i64 && x > 0)
                .count();
            if new <= max {
                ans = i;
                max = new;
            }
        }

        ans as i32
    }

    fn floyd_warshall(n: usize, edges: &[(usize, usize, i64)]) -> Vec<Vec<i64>> {
        let mut dist = vec![vec![INF; n]; n];

        for (i, row) in dist.iter_mut().enumerate() {
            row[i] = 0;
        }

        for &(u, v, w) in edges {
            if w < dist[u][v] {
                dist[u][v] = w;
                dist[v][u] = w;
            }
        }

        for k in 0..n {
            for i in 0..n {
                if dist[i][k] == INF {
                    continue;
                }
                for j in 0..n {
                    if dist[k][j] == INF {
                        continue;
                    }
                    let through_k = dist[i][k] + dist[k][j];
                    if dist[i][j] > through_k {
                        dist[i][j] = through_k;
                    }
                }
            }
        }

        dist
    }
}
