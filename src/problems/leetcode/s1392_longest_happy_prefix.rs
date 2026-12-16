//! # 1392. Longest Happy Prefix
//! 来源: LeetCode | 链接: https://leetcode.com/problems/longest-happy-prefix/description/
//! 难度: Hard ｜ 标签: KMP lps
//! 归属: Quest · Two Pointer - Q2 | Date: 2026-12-16

pub struct Solution;
impl Solution {
    pub fn longest_prefix(s: String) -> String {
        let b = s.as_bytes();
        let mut len = 0_usize;
        let mut i = 1_usize;
        let n = b.len();
        let mut lps = vec![0; n];

        while i < n {
            if b[i] == b[len] {
                len += 1;
                lps[i] = len;
                i += 1;
            } else if len > 0 {
                len = lps[len - 1];
            } else {
                lps[i] = 0;
                i += 1;
            }
        }
        let pre_len = lps[n - 1];

        s[..pre_len].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::longest_prefix("level".to_string()),
            "l".to_string()
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::longest_prefix("ababab".to_string()),
            "abab".to_string()
        );
    }
}
