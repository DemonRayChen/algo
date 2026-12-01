//! # 0459. Repeated Substring Pattern
//! 来源: LeetCode | 链接: https://leetcode.com/problems/repeated-substring-pattern/description/
//! 难度: Medium ｜ 标签: String, String Matching, Z Algorithm, Knuth-Morris-Pratt Algorithm
//! 归属: Quest · String Matching - Q1 | Date: 2026-12-01

pub struct Solution;

impl Solution {
    pub fn repeated_substring_pattern(s: String) -> bool {
        // 暴力 -- 时间 O(n) 空间O(n)
        // let n = s.len();
        // let s = s.chars().collect::<Vec<char>>();
        //
        // for size in 1..=(n / 2) {
        //     if !n.is_multiple_of(size) {
        //         continue;
        //     }
        //     let repeated = &s[..size];
        //     if s.chunks(size).all(|w| w == repeated) {
        //         return true;
        //     }
        // }
        // false

        // B: 拼接 + contains
        // 把原始字符串 拼接起来,如果原始字符串满足 子串重复构成的条件,
        // 则新的字符串内部必然有一个和之前子串和原始字符串相同
        // let t = format!("{s}{s}");
        // t[1..t.len() - 1].contains(&s)

        // C: KMP - lps 计算 border
        let b = s.as_bytes();
        let n = b.len();
        if n == 0 {
            return false;
        }
        let mut lps = vec![0usize; n];
        for i in 1..n {
            let mut j = lps[i - 1];
            while j > 0 && b[i] != b[j] {
                j = lps[j - 1]
            }
            if b[i] == b[j] {
                j += 1;
            }
            lps[i] = j;
        }

        let border = lps[n - 1];
        border > 0 && n.is_multiple_of(n - border)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert!(Solution::repeated_substring_pattern("abab".to_string()));
    }

    #[test]
    fn test2() {
        assert!(!Solution::repeated_substring_pattern("aba".to_string()));
    }

    #[test]
    fn test3() {
        assert!(Solution::repeated_substring_pattern(
            "abcabcabcabc".to_string()
        ));
    }
}
