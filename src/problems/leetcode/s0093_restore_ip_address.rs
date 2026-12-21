//! # 0093. Restore IP Addresses
//! 来源: LeetCode | 链接: https://leetcode.com/problems/restore-ip-addresses/description/
//! 难度: Medium ｜ 标签: Backtracking
//! 归属: Quest · Backtracking - Q2 | Date: 2026-12-21

pub struct Solution;

impl Solution {
    pub fn restore_ip_addresses(s: String) -> Vec<String> {
        let b = s.as_bytes();
        let mut ans: Vec<String> = Vec::new();
        let mut item = [0_u8; 4];

        Self::backtracking(&mut ans, b, &mut item, 0, 0);

        ans
    }

    pub fn backtracking(
        ans: &mut Vec<String>,
        src: &[u8],
        item: &mut [u8],
        src_idx: usize,
        dst_idx: usize,
    ) {
        if dst_idx == 4 {
            if src_idx == src.len() {
                ans.push(
                    item.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<String>>()
                        .join("."),
                );
            }
            return;
        }
        if src_idx >= src.len() {
            return;
        }

        let mut val = 0i32;
        for count in 1..=3 {
            if src_idx + count > src.len() {
                break;
            }
            val = val * 10 + (src[src_idx + count - 1] - b'0') as i32;
            if val > 255 {
                break;
            }
            if count > 1 && src[src_idx] == b'0' {
                break;
            }

            item[dst_idx] = val as u8;
            Self::backtracking(ans, src, item, src_idx + count, dst_idx + 1);
        }
    }
}
