//! # 0482. License Key Formatting
//! 来源: LeetCode | 链接: https://leetcode.com/problems/license-key-formatting/description/
//! 难度: Easy ｜ 标签: String Principal
//! 归属: Quest · String - Q2 | Date: 2026-11-30

pub struct Solution;

impl Solution {
    pub fn license_key_formatting(s: String, k: i32) -> String {
        // fn chunks_frongcct_small<T>(data: &[T], size: usize) -> Vec<&[T]> {
        //     if size == 0 {
        //         return vec![];
        //     }
        //
        //     let remainder = data.len() % size;
        //     if remainder == 0 {
        //         return data.chunks(size).collect();
        //     }
        //     let mut chunks = vec![&data[..remainder]];
        //     chunks.extend(data[remainder..].chunks(size));
        //     chunks
        // }
        //
        // let chars: Vec<char> = s.replace("-", "").chars().collect();
        // let chunked: Vec<String> = chunks_front_small(&chars, k as usize)
        //     .iter()
        //     .map(|&c| c.iter().collect())
        //     .collect();
        // chunked.join("-").to_uppercase()

        // rust 版的 chunk 时间O(N) 空间 O(m + g)
        // s.chars()
        //     .filter(|&c| c != '-')
        //     .collect::<Vec<char>>()
        //     .rchunks(k as usize)
        //     .rev()
        //     .map(|chunk| {
        //         chunk
        //             .iter()
        //             .map(|&c| c.to_ascii_uppercase())
        //             .collect::<String>()
        //     })
        //     .collect::<Vec<String>>()
        //     .join("-")

        // 数学计数拼接 时间 O(N) 空间 O(m)
        let k = k as usize;
        let chars: Vec<char> = s.chars().filter(|&c| c != '-').collect();
        let n = chars.len();
        if n == 0 {
            return String::new();
        }

        // 首组长度：n%k 有余数时是余数，整除时是 k
        let first = (n - 1) % k + 1;

        // 容量 = 字符数 + 连接符数 (n-1)/k
        let mut out = String::with_capacity(n + (n - 1) / k);
        for &c in &chars[..first] {
            out.push(c.to_ascii_uppercase());
        }
        for chunk in chars[first..].chunks(k) {
            out.push('-');
            out.extend(chunk.iter().map(|&c| c.to_ascii_uppercase()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(
            Solution::license_key_formatting("5F3Z-2e-9-w".to_string(), 4),
            "5F3Z-2E9W".to_string()
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            Solution::license_key_formatting("2-5g-3-J".to_string(), 2),
            "2-5G-3J".to_string()
        );
    }
}
