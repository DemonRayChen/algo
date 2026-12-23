//! # 0952. Longest Consecutive Sequence
//! 来源: LeetCode | 链接: https://leetcode.com/problems/largest-component-size-by-common-factor/
//! 难度: Hard ｜ 标签: Array, HashTable, Union-Find
//! 归属: Quest · Union Find - Q2 | Date: 2026-12-23

pub struct Solution;

struct DSU {
    parent: Vec<usize>,
}

impl DSU {
    fn new(n: usize) -> Self {
        DSU {
            parent: (0..n).collect(),
        }
    }

    /// 路径压缩（迭代）
    fn find(&mut self, x: usize) -> usize {
        let mut x = x;
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    /// 合并两组（任意方向即可，不需要按大小）
    fn union(&mut self, x: usize, y: usize) {
        let (rx, ry) = (self.find(x), self.find(y));
        if rx != ry {
            self.parent[ry] = rx;
        }
    }
}

impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let n = n as usize;
        let mut dsu = DSU::new(n);
        let mut results = Vec::with_capacity(requests.len());

        for request in &requests {
            let x = request[0] as usize;
            let y = request[1] as usize;

            // ① 先查 x 和 y 的根
            let rx = dsu.find(x);
            let ry = dsu.find(y);

            // ② 已经同组 → 无需合并，直接接受
            if rx == ry {
                results.push(true);
                continue;
            }

            // ③ 逐一检查 restriction：合并会不会导致 (a,b) 同组？
            let mut valid = true;
            for r in &restrictions {
                let a = r[0] as usize;
                let b = r[1] as usize;
                let ra = dsu.find(a);
                let rb = dsu.find(b);

                // 核心判断：(a,b) 分别在 x组 和 y组 → 合并后同组 → 违反
                if (ra == rx && rb == ry) || (ra == ry && rb == rx) {
                    valid = false;
                    break;
                }
            }

            // ④ 无冲突则合并
            if valid {
                results.push(true);
                dsu.union(x, y);
            } else {
                results.push(false);
            }
        }

        results
    }
}
