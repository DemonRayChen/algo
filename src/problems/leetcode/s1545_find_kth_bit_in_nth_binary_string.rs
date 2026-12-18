//! # 1545. Find Kth Bit in Nth Binary String
//! 来源: LeetCode | 链接: https://leetcode.com/problems/find-kth-bit-in-nth-binary-string/description/
//! 难度: Medium ｜ 标签: Linked List, Recursion
//! 归属: Quest · Recursion - Q2 | Date: 2026-12-17

pub struct Solution;
impl Solution {
    pub fn find_kth_bit(n: i32, k: i32) -> char {
        // let s = vec![0; 1];
        // Solution::recursion(s, n - 1, k as usize)

        let (mut n, mut k) = (n, k);
        let mut flipped = false;

        while n > 1 {
            let mid = 1_i64 << (n - 1);
            if (k as i64) == mid {
                return if flipped { '1' } else { '0' };
            } else if (k as i64) > mid {
                k = (2 * mid - k as i64) as i32;
                flipped = !flipped;
            }
            n -= 1;
        }
        if flipped { '1' } else { '0' }
    }

    pub fn recursion(nums: Vec<u8>, n: i32, k: usize) -> char {
        if nums.len() >= k {
            return if nums[k - 1] == 0 { '0' } else { '1' };
        }
        if n <= 0 {
            return '0';
        }
        let rev: Vec<u8> = nums
            .iter()
            .rev()
            .map(|&b| if b == 0 { 1 } else { 0 })
            .collect();

        let s: Vec<u8> = nums
            .into_iter()
            .chain(std::iter::once(1))
            .chain(rev)
            .collect();
        Solution::recursion(s, n - 1, k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::find_kth_bit(3, 1), '0');
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::find_kth_bit(4, 11), '1');
    }
}
