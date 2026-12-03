// KMP 模板

//! longest prefix and suffix 计算
//! 计算不同的前后缀相同的数组
pub fn build_lps(pat: &[u8]) -> Vec<usize> {
    let n = pat.len();
    let mut pi = vec![0; n];
    for i in 1..n {
        let mut j = pi[i - 1];
        while j > 0 && pat[i] != pat[j] {
            j = pi[j - 1];
        }
        if pat[i] == pat[j] {
            j += 1;
        }
        pi[i] = j;
    }
    pi
}

// kmp search
pub fn kmp_search(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    if pattern.is_empty() {
        return Vec::new();
    }
    let pi = build_lps(pattern);
    let m = pattern.len();
    let mut res = Vec::new();
    let mut j = 0;
    for (i, &item) in text.iter().enumerate() {
        while j > 0 && item != pattern[j] {
            j = pi[j - 1];
        }
        if item == pattern[j] {
            j += 1;
        }
        if j == m {
            res.push(i + 1 - m);
            j = pi[j - 1];
        }
    }
    res
}
