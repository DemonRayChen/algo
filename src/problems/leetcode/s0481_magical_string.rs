//! # 0481. Magical String
//! 来源: LeetCode | 链接: https://leetcode.com/problems/magical-string/description/
//! 难度: Medium ｜ 标签: Two Pointer
//! 归属: Quest · Two Pointer - Q3 | Date: 2026-12-15

pub struct Solution;
impl Solution {
    pub fn magical_string(n: i32) -> i32 {
        let n = n as usize;
        if n == 0 {
            return 0;
        }
        if n <= 3 {
            return 1;
        }

        let mut s: Vec<u8> = Vec::with_capacity(n * 2);
        s.extend_from_slice(&[1, 2, 2]);

        let mut read = 2_usize;
        let mut cur: u8 = 1;

        while s.len() < n {
            let cnt = s[read] as usize;
            for _ in 0..cnt {
                s.push(cur);
            }
            read += 1;
            cur = 3 - cur;
        }

        s[..n].iter().filter(|&&v| v == 1).count() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::magical_string(6), 3);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::magical_string(1), 1);
    }
}
