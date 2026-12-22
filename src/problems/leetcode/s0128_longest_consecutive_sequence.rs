//! # 0128. Longest Consecutive Sequence
//! 来源: LeetCode | 链接: https://leetcode.com/problems/longest-consecutive-sequence/description/
//! 难度: Medium ｜ 标签: Array, HashTable, Union-Find
//! 归属: Quest · Recursion Quiz2 - Q2 | Date: 2026-12-22

pub struct Solution;

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![0; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
    }
}

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0;
        }

        use std::collections::HashMap;
        let mut map: HashMap<i32, usize> = HashMap::new();
        let mut uf = UnionFind::new(nums.len());

        for (i, &num) in nums.iter().enumerate() {
            if map.contains_key(&num) {
                continue;
            }
            map.insert(num, i);
            uf.size[i] = 1;
        }

        for (i, &num) in nums.iter().enumerate() {
            if !map.contains_key(&num) {
                continue;
            }
            if let Some(&j) = map.get(&(num + 1)) {
                uf.union(i, j);
            }
        }

        *uf.size.iter().max().unwrap() as i32

        // hastset 版本
        // use std::collections::HashSet;
        // let set: HashSet<i32> = nums.iter().copied().collect();
        // let mut longest = 0;
        //
        // for &num in &set {
        //     if set.contains(&(num - 1)) {
        //         continue;
        //     }
        //
        //     let mut current = num;
        //     let mut length = 1;
        //     while set.contains(&(current + 1)) {
        //         current += 1;
        //         length += 1;
        //     }
        //
        //     longest = longest.max(length)
        // }
        //
        // longest
    }
}
