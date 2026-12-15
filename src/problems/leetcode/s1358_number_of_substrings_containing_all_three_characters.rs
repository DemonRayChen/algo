//! # 1358. https://leetcode.com/problems/number-of-substrings-containing-all-three-characters/description/
//! 来源: LeetCode | 链接: https://leetcode.com/problems/3sum-closest/description/
//! 难度: Medium ｜ 标签: Sliding Window
//! 归属: Quest · Sliding Window - Q2 | Date: 2026-12-15

use std::collections::HashMap;
pub struct Solution;
impl Solution {
    pub fn check_char_sum(count_map: &HashMap<char, i32>) -> bool {
        count_map.get(&'a').is_some_and(|&v| v > 0)
            && count_map.get(&'a').is_some_and(|&v| v > 0)
            && count_map.get(&'a').is_some_and(|&v| v > 0)
    }
    pub fn number_of_substrings(s: String) -> i32 {
        let n = s.len();
        let chars: Vec<char> = s.chars().collect();
        let mut count = [0i32; 3]; // [a的数量, b的数量, c的数量]
        let mut ans = 0_i32;
        let mut l = 0_usize;

        for r in 0..n {
            // 扩张
            count[(chars[r] as u8 - b'a') as usize] += 1;

            // 收缩：chars[l] 有多余的才移除（保证窗口最小）
            while l <= r && count[(chars[l] as u8 - b'a') as usize] > 1 {
                count[(chars[l] as u8 - b'a') as usize] -= 1;
                l += 1;
            }

            // [l, r] 是以 r 结尾的最小合法窗口
            if count[0] > 0 && count[1] > 0 && count[2] > 0 {
                ans += (l + 1) as i32;
            }
        }

        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::number_of_substrings("abcabc".to_string()), 10);
    }
    #[test]
    fn test2() {
        assert_eq!(Solution::number_of_substrings("aaacb".to_string()), 3);
    }
}
