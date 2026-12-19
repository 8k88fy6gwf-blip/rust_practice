//! Strings, stacks, sliding window, parsing.

use std::collections::{HashMap, HashSet, VecDeque};

pub fn length_of_longest_substring(s: String) -> i32 {
    let mut last: HashMap<u8, i32> = HashMap::new();
    let (mut start, mut best) = (0i32, 0i32);
    for (i, b) in s.bytes().enumerate() {
        if let Some(&p) = last.get(&b) {
            if p >= start {
                start = p + 1;
            }
        }
        last.insert(b, i as i32);
        best = best.max(i as i32 - start + 1);
    }
    best
}

pub fn longest_palindrome(s: String) -> String {
    let bytes = s.as_bytes();
    let n = bytes.len();
    let mut best = (0usize, 0usize);
    for center in 0..n {
        for (mut l, mut r) in [
            (center as i32, center as i32),
            (center as i32, center as i32 + 1),
        ] {
            while l >= 0 && r < n as i32 && bytes[l as usize] == bytes[r as usize] {
                if (r - l + 1) as usize > best.1 - best.0 {
                    best = (l as usize, (r + 1) as usize);
                }
                l -= 1;
                r += 1;
            }
        }
    }
    s[best.0..best.1].to_string()
}

pub fn convert(s: String, num_rows: i32) -> String {
    let rows = num_rows as usize;
    if rows == 1 || rows >= s.len() {
        return s;
    }
    let mut out = vec![String::new(); rows];
    let mut r = 0usize;
    let mut down = false;
    for ch in s.chars() {
        out[r].push(ch);
        if r == 0 {
            down = true;
        } else if r == rows - 1 {
            down = false;
        }
        if down {
            r += 1;
        } else {
            r -= 1;
        }
    }
    out.concat()
}

pub fn reverse(x: i32) -> i32 {
    let mut n = i64::from(x);
    let mut rev: i64 = 0;
    while n != 0 {
        rev = rev * 10 + n % 10;
        n /= 10;
    }
    if (-2_147_483_648..=2_147_483_647).contains(&rev) {
        rev as i32
    } else {
        0
    }
}

pub fn my_atoi(s: String) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    let mut sign = 1i64;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        if b[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut num: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        num = num * 10 + i64::from(b[i] - b'0');
        num = num.min(3_000_000_000);
        i += 1;
    }
    let v = sign * num;
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub fn int_to_roman(num: i32) -> String {
    const VALS: &[(i32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut n = num;
    let mut out = String::new();
    for &(v, sym) in VALS {
        while n >= v {
            out.push_str(sym);
            n -= v;
        }
    }
    out
}

pub fn roman_to_int(s: String) -> i32 {
    let val = |c: u8| match c {
        b'I' => 1,
        b'V' => 5,
        b'X' => 10,
        b'L' => 50,
        b'C' => 100,
        b'D' => 500,
        b'M' => 1000,
        _ => 0,
    };
    let b = s.as_bytes();
    let mut total = 0;
    for i in 0..b.len() {
        let v = val(b[i]);
        if i + 1 < b.len() && v < val(b[i + 1]) {
            total -= v;
        } else {
            total += v;
        }
    }
    total
}

pub fn longest_common_prefix(strs: Vec<String>) -> String {
    if strs.is_empty() {
        return String::new();
    }
    let first = strs[0].as_bytes();
    let mut len = first.len();
    for s in &strs[1..] {
        len = len.min(s.len());
        let b = s.as_bytes();
        let mut k = 0;
        while k < len && b[k] == first[k] {
            k += 1;
        }
        len = k;
    }
    String::from_utf8_lossy(&first[..len]).to_string()
}

pub fn is_valid(s: String) -> bool {
    let mut st = Vec::new();
    for b in s.bytes() {
        match b {
            b'(' | b'[' | b'{' => st.push(b),
            b')' => {
                if st.pop() != Some(b'(') {
                    return false;
                }
            }
            b']' => {
                if st.pop() != Some(b'[') {
                    return false;
                }
            }
            b'}' => {
                if st.pop() != Some(b'{') {
                    return false;
                }
            }
            _ => return false,
        }
    }
    st.is_empty()
}

pub fn str_str(haystack: String, needle: String) -> i32 {
    if needle.is_empty() {
        return 0;
    }
    haystack.find(&needle).map_or(-1, |i| i as i32)
}

pub fn multiply(num1: String, num2: String) -> String {
    if num1 == "0" || num2 == "0" {
        return "0".to_string();
    }
    let a: Vec<i32> = num1.bytes().rev().map(|b| i32::from(b - b'0')).collect();
    let b: Vec<i32> = num2.bytes().rev().map(|b| i32::from(b - b'0')).collect();
    let mut res = vec![0i32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            res[i + j] += x * y;
        }
    }
    let mut carry = 0;
    for v in res.iter_mut() {
        let t = *v + carry;
        *v = t % 10;
        carry = t / 10;
    }
    while res.len() > 1 && *res.last().unwrap() == 0 {
        res.pop();
    }
    res.iter()
        .rev()
        .map(|d| char::from(b'0' + *d as u8))
        .collect()
}

pub fn length_of_last_word(s: String) -> i32 {
    s.split_whitespace().last().map_or(0, |w| w.len() as i32)
}

pub fn simplify_path(path: String) -> String {
    let mut st: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                st.pop();
            }
            other => st.push(other),
        }
    }
    format!("/{}", st.join("/"))
}

pub fn min_window(s: String, t: String) -> String {
    let sb = s.as_bytes();
    let tb = t.as_bytes();
    let mut need = [0i32; 128];
    let mut have = [0i32; 128];
    for &b in tb {
        need[b as usize] += 1;
    }
    let required: i32 = need.iter().filter(|&&x| x > 0).count() as i32;
    let (mut formed, mut best_len, mut best_start) = (0, usize::MAX, 0);
    let mut l = 0;
    for (r, &b) in sb.iter().enumerate() {
        let idx = b as usize;
        if need[idx] > 0 {
            have[idx] += 1;
            if have[idx] == need[idx] {
                formed += 1;
            }
        }
        while formed == required {
            if r - l + 1 < best_len {
                best_len = r - l + 1;
                best_start = l;
            }
            let lb = sb[l] as usize;
            if need[lb] > 0 {
                have[lb] -= 1;
                if have[lb] < need[lb] {
                    formed -= 1;
                }
            }
            l += 1;
        }
    }
    if best_len == usize::MAX {
        String::new()
    } else {
        s[best_start..best_start + best_len].to_string()
    }
}

pub fn is_palindrome(s: String) -> bool {
    let b: Vec<u8> = s
        .bytes()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let (mut l, mut r) = (0i32, b.len() as i32 - 1);
    while l < r {
        if b[l as usize] != b[r as usize] {
            return false;
        }
        l += 1;
        r -= 1;
    }
    true
}

pub fn eval_rpn(tokens: Vec<String>) -> i32 {
    let mut st = Vec::new();
    for tok in tokens {
        match tok.as_str() {
            "+" | "-" | "*" | "/" => {
                let b = st.pop().unwrap();
                let a: i32 = st.pop().unwrap();
                let v = match tok.as_str() {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    _ => a / b,
                };
                st.push(v);
            }
            _ => st.push(tok.parse::<i32>().unwrap()),
        }
    }
    st[0]
}

pub fn reverse_words(s: String) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

pub fn is_isomorphic(s: String, t: String) -> bool {
    let (mut m1, mut m2) = ([0i32; 256], [0i32; 256]);
    let (sb, tb) = (s.as_bytes(), t.as_bytes());
    if sb.len() != tb.len() {
        return false;
    }
    for i in 0..sb.len() {
        let (a, b) = (sb[i] as usize, tb[i] as usize);
        if m1[a] == 0 && m2[b] == 0 {
            m1[a] = i as i32 + 1;
            m2[b] = i as i32 + 1;
        } else if m1[a] != m2[b] {
            return false;
        }
    }
    true
}

pub fn calculate(s: String) -> i32 {
    let mut st: Vec<i64> = Vec::new();
    let mut num = 0i64;
    let mut op = b'+';
    let bytes = s.as_bytes();
    for i in 0..=bytes.len() {
        let c = if i < bytes.len() { bytes[i] } else { b'+' };
        if c.is_ascii_digit() {
            num = num * 10 + i64::from(c - b'0');
        } else if c != b' ' {
            match op {
                b'+' => st.push(num),
                b'-' => st.push(-num),
                b'*' => {
                    let last = st.pop().unwrap();
                    st.push(last * num);
                }
                b'/' => {
                    let last = st.pop().unwrap();
                    st.push(last / num);
                }
                _ => {}
            }
            op = c;
            num = 0;
        }
    }
    st.iter().sum::<i64>() as i32
}

pub fn word_pattern(pattern: String, s: String) -> bool {
    let words: Vec<&str> = s.split_whitespace().collect();
    let pchars: Vec<char> = pattern.chars().collect();
    if words.len() != pchars.len() {
        return false;
    }
    let mut p2w: HashMap<char, &str> = HashMap::new();
    let mut w2p: HashMap<&str, char> = HashMap::new();
    for (&ch, &w) in pchars.iter().zip(words.iter()) {
        if let Some(&prev) = p2w.get(&ch) {
            if prev != w {
                return false;
            }
        } else if w2p.contains_key(w) {
            return false;
        } else {
            p2w.insert(ch, w);
            w2p.insert(w, ch);
        }
    }
    true
}

pub fn is_subsequence(s: String, t: String) -> bool {
    let mut it = t.bytes();
    s.bytes().all(|c| it.any(|x| x == c))
}

pub fn decode_string(s: String) -> String {
    let mut st: Vec<(String, usize)> = Vec::new();
    let (mut cur, mut num) = (String::new(), 0usize);
    for b in s.bytes() {
        if b.is_ascii_digit() {
            num = num * 10 + (b - b'0') as usize;
        } else if b == b'[' {
            st.push((std::mem::take(&mut cur), num));
            num = 0;
        } else if b == b']' {
            let (prev, count) = st.pop().unwrap();
            cur = prev + &cur.repeat(count);
        } else {
            cur.push(b as char);
        }
    }
    cur
}

pub fn character_replacement(s: String, k: i32) -> i32 {
    let mut count = [0i32; 26];
    let (mut l, mut maxf, mut best) = (0usize, 0i32, 0i32);
    let b = s.as_bytes();
    for r in 0..b.len() {
        let idx = (b[r] - b'A') as usize;
        count[idx] += 1;
        maxf = maxf.max(count[idx]);
        while (r - l + 1) as i32 - maxf > k {
            count[(b[l] - b'A') as usize] -= 1;
            l += 1;
        }
        best = best.max((r - l + 1) as i32);
    }
    best
}

pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
    let (sb, pb) = (s.as_bytes(), p.as_bytes());
    let (n, m) = (sb.len(), pb.len());
    let mut out = Vec::new();
    if m > n {
        return out;
    }
    let mut need = [0i32; 26];
    let mut win = [0i32; 26];
    for &b in pb {
        need[(b - b'a') as usize] += 1;
    }
    for i in 0..n {
        win[(sb[i] - b'a') as usize] += 1;
        if i >= m {
            win[(sb[i - m] - b'a') as usize] -= 1;
        }
        if i + 1 >= m && win == need {
            out.push((i + 1 - m) as i32);
        }
    }
    out
}

pub fn compress(chars: &mut Vec<char>) -> i32 {
    let (mut write, mut i) = (0usize, 0usize);
    let n = chars.len();
    while i < n {
        let ch = chars[i];
        let mut j = i;
        while j < n && chars[j] == ch {
            j += 1;
        }
        chars[write] = ch;
        write += 1;
        let count = j - i;
        if count > 1 {
            for digit in count.to_string().chars() {
                chars[write] = digit;
                write += 1;
            }
        }
        i = j;
    }
    write as i32
}

pub fn check_inclusion(s1: String, s2: String) -> bool {
    let (a, b) = (s1.as_bytes(), s2.as_bytes());
    if a.len() > b.len() {
        return false;
    }
    let (mut need, mut win) = ([0i32; 26], [0i32; 26]);
    for &c in a {
        need[(c - b'a') as usize] += 1;
    }
    for (i, &c) in b.iter().enumerate() {
        win[(c - b'a') as usize] += 1;
        if i >= a.len() {
            win[(b[i - a.len()] - b'a') as usize] -= 1;
        }
        if i + 1 >= a.len() && win == need {
            return true;
        }
    }
    false
}

fn is_pal_range(b: &[u8], mut l: usize, mut r: i32) -> bool {
    while (l as i32) < r {
        if b[l] != b[r as usize] {
            return false;
        }
        l += 1;
        r -= 1;
    }
    true
}

pub fn valid_palindrome(s: String) -> bool {
    let b = s.as_bytes();
    let (mut l, mut r) = (0usize, b.len() as i32 - 1);
    while (l as i32) < r {
        if b[l] != b[r as usize] {
            return is_pal_range(b, l + 1, r) || is_pal_range(b, l, r - 1);
        }
        l += 1;
        r -= 1;
    }
    true
}

pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
    let n = temperatures.len();
    let mut out = vec![0; n];
    let mut st: Vec<usize> = Vec::new();
    for i in 0..n {
        while let Some(&j) = st.last() {
            if temperatures[i] > temperatures[j] {
                st.pop();
                out[j] = (i - j) as i32;
            } else {
                break;
            }
        }
        st.push(i);
    }
    out
}

#[allow(dead_code)]
fn _unused_imports() {
    let _: HashSet<i32> = HashSet::new();
    let _: VecDeque<i32> = VecDeque::new();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_and_sliding_window() {
        assert_eq!(length_of_longest_substring("abcabcbb".into()), 3);
        assert_eq!(longest_palindrome("babad".into()), "bab");
        assert_eq!(convert("PAYPALISHIRING".into(), 3), "PAHNAPLSIIGYIR");
        assert_eq!(reverse(-123), -321);
        assert_eq!(my_atoi("   -42abc".into()), -42);
        assert_eq!(int_to_roman(1994), "MCMXCIV");
        assert_eq!(roman_to_int("MCMXCIV".into()), 1994);
        assert_eq!(
            longest_common_prefix(vec!["flower".into(), "flow".into(), "flight".into()]),
            "fl"
        );
        assert!(is_valid("()[]{}".into()));
        assert_eq!(str_str("sadbutsad".into(), "sad".into()), 0);
        assert_eq!(multiply("123".into(), "456".into()), "56088");
        assert_eq!(length_of_last_word("Hello World  ".into()), 5);
        assert_eq!(simplify_path("/a/./b/../../c/".into()), "/c");
        assert_eq!(min_window("ADOBECODEBANC".into(), "ABC".into()), "BANC");
        assert!(is_palindrome("A man, a plan, a canal: Panama".into()));
        assert_eq!(
            eval_rpn(vec![
                "2".into(),
                "1".into(),
                "+".into(),
                "3".into(),
                "*".into()
            ]),
            9
        );
        assert_eq!(reverse_words("the sky is blue".into()), "blue is sky the");
        assert!(is_isomorphic("egg".into(), "add".into()));
        assert_eq!(calculate("3+2*2".into()), 7);
        assert!(word_pattern("abba".into(), "dog cat cat dog".into()));
        assert!(is_subsequence("abc".into(), "ahbgdc".into()));
        assert_eq!(decode_string("3[a2[c]]".into()), "accaccacc");
        assert_eq!(character_replacement("AABABBA".into(), 1), 4);
        assert_eq!(find_anagrams("cbaebabacd".into(), "abc".into()), vec![0, 6]);
        let mut chars: Vec<char> = "aabbccc".chars().collect();
        assert_eq!(compress(&mut chars), 6);
        assert!(check_inclusion("ab".into(), "eidbaooo".into()));
        assert!(valid_palindrome("abca".into()));
        assert_eq!(
            daily_temperatures(vec![73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
    }
}
