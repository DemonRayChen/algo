//! # 0952. Longest Consecutive Sequence
//! 来源: LeetCode | 链接: https://leetcode.com/problems/largest-component-size-by-common-factor/
//! 难度: Hard ｜ 标签: Array, HashTable, Union-Find
//! 归属: Quest · Union Find - Q2 | Date: 2026-12-23

pub struct Solution;

struct UnionFind {
    parent: Vec<usize>,
    sz: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize, nums: &[i32]) -> Self {
        let mut parent = (0..n).collect();
        let mut sz = vec![0usize; n];

        for &num in nums {
            sz[num as usize] = 1;
        }

        UnionFind { parent, sz }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut x = x;
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, x: usize, y: usize) {
        // 判断两个店是否有同一个 parent, 如果有则退出当前 union
        let (rx, ry) = (self.find(x), self.find(y));
        if rx == ry {
            return;
        }

        // 让size 大的位置节点作为 parent
        let (rx, ry) = if self.sz[rx] < self.sz[ry] {
            (ry, rx)
        } else {
            (rx, ry)
        };

        self.parent[ry] = rx; // 把 ry 的父亲节点还成 rx
        self.sz[rx] += self.sz[ry]; // 更新新的 parent 的 size
    }

    fn component_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.sz[root]
    }
}

pub fn smallest_prime_factors(n: usize) -> Vec<usize> {
    let mut spf: Vec<usize> = (0..=n).collect();
    let mut i = 2;
    while i * i <= n {
        if spf[i] == i {
            let mut j = i * i;
            while j <= n {
                if spf[j] == j {
                    spf[j] = i;
                }
                j += i;
            }
        }
        i += 1;
    }
    spf
}

impl Solution {
    pub fn largest_component_size(nums: Vec<i32>) -> i32 {
        let max_val = *nums.iter().max().unwrap() as usize;

        let mut dsu = UnionFind::new(max_val + 1, &nums);

        let spf = smallest_prime_factors(max_val);

        for &num in &nums {
            let mut x = num as usize;
            while x > 1 {
                let p = spf[x];
                dsu.union(num as usize, p);
                while x.is_multiple_of(p) {
                    x /= p;
                }
            }
        }

        let mut max_size = 0;
        for &num in &nums {
            let s = dsu.component_size(num as usize);
            if s > max_size {
                max_size = s;
            }
        }

        max_size as i32
    }
}
