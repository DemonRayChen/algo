//! # 0796. Rotate String
//! 来源: LeetCode | 链接: https://leetcode.com/problems/repeated-substring-pattern/description/
//! 难度: Easy ｜ 标签: String, String Matching, Z Algorithm, Knuth-Morris-Pratt Algorithm
//! 归属: Quest · String Matching - Q2 | Date: 2026-12-01

pub struct Solution;

impl Solution {
    pub fn rotate_string(s: String, goal: String) -> bool {
        // A: O(N)
        if s.len() != goal.len() {
            return false;
        }
        // let t = format!("{s}{s}");
        // t.contains(&goal)

        // B: 联系一下 KMP O(n);
        fn build_lps(pat: &[u8]) -> Vec<usize> {
            let n = pat.len();
            let mut lps = vec![0usize; n];
            let mut len = 0;
            let mut i = 1;
            while i < n {
                if pat[i] == pat[len] {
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
            lps
        }

        fn kmp_search(text: &[u8], pat: &[u8]) -> Vec<usize> {
            let lps = build_lps(pat);
            let mut res = Vec::new();
            let mut j = 0;
            for (i, &c) in text.iter().enumerate() {
                while j > 0 && c != pat[j] {
                    j = lps[j - 1]
                }
                if c == pat[j] {
                    j += 1;
                }
                if j == pat.len() {
                    res.push(i + 1 - j);
                    j = lps[j - 1];
                }
            }
            res
        }

        let ts = format!("{s}{s}");
        let t = ts.as_bytes();
        let g = goal.as_bytes();
        !kmp_search(t, g).is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert!(Solution::rotate_string(
            "abcde".to_string(),
            "cdeab".to_string()
        ));
    }

    #[test]
    fn test2() {
        assert!(!Solution::rotate_string(
            "abcde".to_string(),
            "abced".to_string()
        ));
    }

    #[test]
    fn test3() {
        assert!(!Solution::rotate_string(
            "abc".to_string(),
            "ab".to_string()
        ));
    }
}
