//! # 0493. Reverse Pairs
//! 来源: LeetCode | 链接: https://leetcode.com/problems/reverse-pairs/description/
//! 难度: Medium | 标签: Divide and Conquer
//! 归属: Quest · Divide and Conquer - Q3 | Date: 2026-12-13

pub struct Solution;

impl Solution {
    pub fn reverse_pairs(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut a = nums;
        let mut buf = vec![0_i32; n];

        sort_count(&mut a, 0, n, &mut buf) as i32
    }
}

fn sort_count(a: &mut Vec<i32>, l: usize, r: usize, buf: &mut Vec<i32>) -> i64 {
    if r - l <= 1 {
        return 0;
    }

    let m = l + (r - l) / 2;
    let left_cnt = sort_count(a, l, m, buf);
    let right_cnt = sort_count(a, m, r, buf);
    let mut ans = left_cnt + right_cnt;

    // 统计两个区间的逆序对数
    let mut j = m;
    for i in l..m {
        while j < r && (a[i] as i64) > 2 * (a[j] as i64) {
            j += 1;
        }
        ans += (j - m) as i64;
    }

    // 归并, 让a[l,r] 整体有序
    let (mut p, mut q, mut k) = (l, m, l);
    while p < m && q < r {
        if a[p] <= a[q] {
            buf[k] = a[p];
            p += 1;
        } else {
            buf[k] = a[q];
            q += 1;
        }
        k += 1;
    }
    while p < m {
        buf[k] = a[p];
        p += 1;
        k += 1;
    }
    while q < r {
        buf[k] = a[q];
        q += 1;
        k += 1;
    }
    a[l..r].copy_from_slice(&buf[l..r]);

    ans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(Solution::reverse_pairs(vec![1, 3, 2, 3, 1]), 2);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::reverse_pairs(vec![2, 4, 3, 5, 1]), 3);
    }
}
