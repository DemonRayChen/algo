//! # 0686. Repeated String Match
//! 来源: LeetCode | 链接: https://leetcode.com/problems/repeated-string-match/description/
//! 难度: Medium ｜ 标签: String, String Matching, Z Algorithm, Knuth-Morris-Pratt Algorithm,
//! Boyer-Moore String-Search Algorithm
//! 归属: Quest · String Matching - Q3 | Date: 2026-12-01

pub struct Solution;

impl Solution {
    pub fn repeated_string_match(a: String, b: String) -> i32 {
        let repeat_count = (b.len() + a.len() - 1) / a.len(); // ceil(b/a)

        // 重复 repeat_count 次
        let s = a.repeat(repeat_count);
        if s.contains(&b) {
            return repeat_count as i32;
        }

        // 再多重复一次
        let s = a.repeat(repeat_count + 1);
        if s.contains(&b) {
            return (repeat_count + 1) as i32;
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::repeated_string_match("abcd".to_string(), "cdabcdab".to_string()),
            3
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            Solution::repeated_string_match("a".to_string(), "aa".to_string()),
            2
        );
    }
}
