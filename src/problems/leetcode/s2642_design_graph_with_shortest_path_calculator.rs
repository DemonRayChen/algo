//! # 2642. Design Graph With Shortest Path Calculator
//! 来源: LeetCode | 链接: https://leetcode.cn/problems/design-graph-with-shortest-path-calculator/description/
//! 难度: Easy ｜ 标签: Shortest Path, Graph
//! 归属: Quest · Shortest Path - Q3 | Date: 2027-01-02

const INF: i64 = i64::MAX / 2;

struct Graph {
    n: i32,
    dist: Vec<Vec<i64>>,
    edges: Vec<(usize, usize, i32)>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Graph {
    fn new(n: i32, edges: Vec<Vec<i32>>) -> Self {
        let n = n as usize;

        let mut dist = vec![vec![INF; n]; n];
        for (i, row) in dist.iter_mut().enumerate() {
            row[i] = 0;
        }

        let mut table: Vec<(usize, usize, i32)> = Vec::new();
        for e in &edges {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2]);
            table.push((u, v, w));
        }

        let mut obj = Self {
            n: n as i32,
            dist,
            edges: table,
        };

        Self::do_floyd_warshall(&mut obj);

        obj
    }

    fn add_edge(&mut self, edge: Vec<i32>) {
        let (u, v, w) = (edge[0] as usize, edge[1] as usize, edge[2]);
        self.edges.push((u, v, w));

        Self::do_floyd_warshall(self);
    }

    fn do_floyd_warshall(&mut self) {
        let n = self.n as usize;
        for (i, row) in self.dist.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = if i == j { 0 } else { INF }
            }
        }

        for &(u, v, w) in &self.edges {
            if (w as i64) < self.dist[u][v] {
                self.dist[u][v] = w as i64;
            }
        }

        for k in 0..n {
            for i in 0..n {
                if self.dist[i][k] == INF {
                    continue;
                }
                for j in 0..n {
                    if self.dist[k][j] == INF {
                        continue;
                    }
                    let through_k = self.dist[i][k] + self.dist[k][j];
                    if through_k < self.dist[i][j] {
                        self.dist[i][j] = through_k;
                    }
                }
            }
        }
    }

    fn shortest_path(&mut self, node1: i32, node2: i32) -> i32 {
        let ans = self.dist[node1 as usize][node2 as usize];
        if ans == INF { -1 } else { ans as i32 }
    }
}
