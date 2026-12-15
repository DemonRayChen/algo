//! # 0424. Longest Repeating Character Replacement
//! 来源: LeetCode | 链接:
//! 难度: Medium ｜ 标签: Sliding Window
//! 归属: Quest · Sliding Window - Q3 | Date: 2026-12-15

pub struct Solution;
impl Solution {
    pub fn character_replacement(s: String, k: i32) -> i32 {
        let k = k as usize;
        let chars: Vec<char> = s.chars().collect();
        let n = chars.len();
        let mut count = [0_usize; 26];
        let mut max_freq = 0_usize;
        let mut l = 0_usize;
        let mut ans = 0_usize;

        for r in 0..n {
            let idx = (chars[r] as u8 - b'A') as usize;
            count[idx] += 1;
            max_freq = max_freq.max(count[idx]);

            while (r - l + 1) - max_freq > k {
                let lidx = (chars[l] as u8 - b'A') as usize;
                count[lidx] -= 1;
                l += 1;
            }
            ans = ans.max(r - l + 1);
        }

        ans as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::character_replacement("ABAB".to_string(), 2), 4);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::character_replacement("AABABBA".to_string(), 1), 4);
    }
}
