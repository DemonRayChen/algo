//! # 1668. Maximum Repeating Substring
//! 来源: LeetCode | 链接: https://leetcode.com/problems/maximum-repeating-substring/description/
//! 难度: Easy ｜ 标签: String Dynamic Programming String Matching
//! 归属: Quest · sequence valley assignment ii - Q2 | Date: 2026-12--03

pub struct Solution;

impl Solution {
    pub fn max_repeating(sequence: String, word: String) -> i32 {
        let n = sequence.len();
        let m = word.len();
        if m == 0 || m > n {
            return 0;
        }

        let mut dp = vec![0; n];
        let mut max_k = 0;

        for i in (m - 1)..n {
            if sequence[i + 1 - m..=i] == word {
                dp[i] = if i >= m { dp[i - m] + 1 } else { 1 };
                max_k = max_k.max(dp[i]);
            }
        }
        max_k
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::max_repeating("ababc".to_string(), "ab".to_string()),
            2
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            Solution::max_repeating("ababc".to_string(), "ba".to_string()),
            1
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            Solution::max_repeating("ababc".to_string(), "ac".to_string()),
            0
        );
    }
}
