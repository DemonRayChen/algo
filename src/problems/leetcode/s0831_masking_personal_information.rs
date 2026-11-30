//! # 0831. Masking Personal Information
//! 来源: LeetCode | 链接: https://leetcode.com/problems/masking-personal-information/description/
//! 难度: Medium ｜ 标签: String
//! 归属: Quest · String - Q3 | Date: 2026-11-30

pub struct Solution;

impl Solution {
    pub fn mask_pii(s: String) -> String {
        // if let Some(idx) = s.find("@") {
        //     let mask = "*****";
        //     let chars = s
        //         .chars()
        //         .map(|c| c.to_ascii_lowercase())
        //         .collect::<Vec<char>>();
        //     let prefix = chars[0].to_string() + mask + &chars[idx - 1].to_string();
        //     let suf = chars[idx..].iter().collect::<String>().to_lowercase();
        //     return prefix + &suf;
        // }
        // let chars = s
        //     .chars()
        //     .rev()
        //     .filter(|&c| c.is_ascii_digit())
        //     .collect::<Vec<char>>();
        // let len = chars.len();
        // let mut res = String::new();
        // for (i, c) in chars.iter().enumerate() {
        //     if i == 4 || i == 7 || i == 10 {
        //         res.push('-');
        //     }
        //     if i >= 4 {
        //         res.push('*');
        //     } else {
        //         res.push(c.to_ascii_lowercase());
        //     }
        // }
        // if len > 10 {
        //     res.push('+');
        // }
        // res.chars().rev().collect::<String>()

        // —— 邮箱 ——
        let lower = s.to_lowercase();
        if let Some((name, domain)) = lower.split_once('@') {
            let first = name.chars().next().unwrap();
            let last = name.chars().last().unwrap();
            return format!("{first}*****{last}@{domain}");
        }

        // —— 电话 ——
        let digits: String = s.chars().filter(char::is_ascii_digit).collect();
        let n = digits.len(); // 题目保证 10 <= n <= 13
        let tail = format!("***-***-{}", &digits[n - 4..]);

        if n > 10 {
            format!("+{}-{tail}", "*".repeat(n - 10))
        } else {
            tail
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::mask_pii("LeetCode@LeetCode.com".to_string()),
            "l*****e@leetcode.com".to_string()
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            Solution::mask_pii("1(234)567-890".to_string()),
            "***-***-7890".to_string()
        );
    }
}
