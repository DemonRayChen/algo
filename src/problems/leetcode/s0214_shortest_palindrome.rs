//! # 0214. Shortest Palindrome
//! 来源: LeetCode | 链接:
//! 难度: Hard ｜ 标签: Rolling Hash
//! 归属: Quest · Two Pointer - Q1 | Date: 2026-12-16

pub struct Solution;
impl Solution {
    pub fn shortest_palindrome(s: String) -> String {
        // let n = s.len();
        // if n <= 1 {
        //     return s;
        // }
        //
        // let b = s.as_bytes();
        //
        // const P1: u64 = 131;
        // const P2: u64 = 1_000_003;
        //
        // let (mut f1, mut f2) = (0_u64, 0_u64);
        // let (mut r1, mut r2) = (0_u64, 0_u64);
        // let (mut pw1, mut pw2) = (1_u64, 1_u64);
        //
        // let mut best = 0_usize;
        //
        // for i in 0..n {
        //     let v = (b[i] as u64) + 1; // 避免 '\0' 的前导零歧义
        //
        //     // 正向 hash
        //     f1 = f1.wrapping_mul(P1).wrapping_add(v);
        //     f2 = f2.wrapping_mul(P2).wrapping_add(v);
        //
        //     // 反向 hash
        //     r1 = r1.wrapping_add(v.wrapping_mul(pw1));
        //     r2 = r2.wrapping_add(v.wrapping_mul(pw2));
        //
        //     // 更新幂
        //     pw1 = pw1.wrapping_mul(P1);
        //     pw2 = pw2.wrapping_mul(P2);
        //
        //     if (f1, f2) == (r1, r2) {
        //         let k = i + 1;
        //         if b[..k].iter().eq(b[..k].iter().rev()) {
        //             best = k;
        //         }
        //     }
        // }
        //
        // let suffix = &s[best..];
        // let mut result: String = suffix.chars().rev().collect();
        // result.push_str(&s);
        // result
        let n = s.len();
        if n <= 1 {
            return s;
        }

        let rev: String = s.chars().rev().collect();
        let concat = format!("{}#{}", s, rev);
        let cb = concat.as_bytes();
        let m = cb.len();

        // 构建 lps
        let mut lps = vec![0; m];
        let mut len = 0_usize;
        let mut i = 1_usize;
        while i < m {
            if cb[i] == cb[len] {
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

        let best = lps[m - 1];

        let suffix = &s[best..];
        let mut result: String = suffix.chars().rev().collect();
        result.push_str(&s);

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::shortest_palindrome("aacecaaa".to_string()),
            "aaacecaaa".to_string()
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::shortest_palindrome("abcd".to_string()),
            "dcbabcd".to_string()
        );
    }
}
