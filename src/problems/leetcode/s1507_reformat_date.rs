//! # 1507. Reformat Date
//! 来源: LeetCode | 链接: https://leetcode.com/problems/reformat-date/description/
//! 难度: Easy ｜ 标签: String
//! 归属: Quest · sequence valley assignment ii - Q1 | Date: 2026-12--03

pub struct Solution;

impl Solution {
    pub fn reformat_date(date: String) -> String {
        let monthes = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let arr: Vec<&str> = date.split(" ").collect();
        fn ordinal_topadded(s: &str, width: usize) -> String {
            let n: i32 = s
                .trim_end_matches(char::is_alphabetic)
                .parse()
                .expect("invalid ordinal");
            format!("{:0width$}", n, width = width)
        }
        let mut month = 1;
        for (i, &m) in monthes.iter().enumerate() {
            if m == arr[1] {
                month = i + 1;
            }
        }
        let m = format!("{:02}", month);

        arr[2].to_string() + "-" + &m + "-" + &ordinal_topadded(arr[0], 2)
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn test1() {}
}
