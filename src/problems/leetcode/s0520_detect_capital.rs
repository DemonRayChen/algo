//! # 0520. Detect Capital
//! 来源: LeetCode | 链接: https://leetcode.com/problems/detect-capital/description/
//! 难度: Easy ｜ 标签: String
//! 归属: Quest · String - Q1 | Date: 2026-11-30

pub struct Solution;

impl Solution {
    pub fn detect_capital_use(word: String) -> bool {
        if word.len() == 1 {
            return true;
        }

        let chars: Vec<char> = word.chars().collect();

        let is_low = |a: char| a >= 'a';

        let all_low = is_low(chars[1]);
        for &c in &chars[1..] {
            if all_low == is_low(c) {
                continue;
            }
            return false;
        }
        all_low || chars[0] <= 'Z'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(Solution::detect_capital_use("USA".to_string()), true);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::detect_capital_use("FlaG".to_string()), false);
    }
}
