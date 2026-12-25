//! LC-13: Advanced String Algorithms (KMP, Z-Algorithm & Manacher).

pub fn prefix_function(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut pi = vec![0usize; n];
    for i in 1..n {
        let mut j = pi[i - 1];
        while j > 0 && s[i] != s[j] {
            j = pi[j - 1];
        }
        if s[i] == s[j] {
            j += 1;
        }
        pi[i] = j;
    }
    pi
}

pub fn kmp_search(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    if pattern.is_empty() {
        return (0..=text.len()).collect();
    }
    let pi = prefix_function(pattern);
    let mut matches = Vec::new();
    let mut j = 0usize;
    for (i, &b) in text.iter().enumerate() {
        while j > 0 && b != pattern[j] {
            j = pi[j - 1];
        }
        if b == pattern[j] {
            j += 1;
            if j == pattern.len() {
                matches.push(i + 1 - j);
                j = pi[j - 1];
            }
        }
    }
    matches
}

pub fn z_algorithm(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    if n == 0 {
        return Vec::new();
    }
    let mut z = vec![0usize; n];
    z[0] = n;
    let (mut l, mut r) = (0usize, 0usize);
    for i in 1..n {
        if i < r {
            z[i] = (r - i).min(z[i - l]);
        }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            l = i;
            r = i + z[i];
        }
    }
    z
}

pub fn longest_palindrome_manacher(s: &[u8]) -> (usize, usize) {
    let n = s.len();
    if n == 0 {
        return (0, 0);
    }

    // Odd-length palindromes centered at i: radius d1[i] means [i-d1+1 .. i+d1-1].
    let mut d1 = vec![0usize; n];
    let (mut l, mut r) = (0isize, -1isize);
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r {
            1usize
        } else {
            d1[(l + r - ii) as usize].min((r - ii + 1) as usize)
        };
        while i >= k && i + k < n && s[i - k] == s[i + k] {
            k += 1;
        }
        d1[i] = k;
        let end = ii + k as isize - 1;
        if end > r {
            l = ii - k as isize + 1;
            r = end;
        }
    }

    // Even-length palindromes centered between i-1 and i.
    let mut d2 = vec![0usize; n];
    l = 0;
    r = -1;
    for i in 0..n {
        let ii = i as isize;
        let mut k = if ii > r {
            0usize
        } else {
            d2[(l + r - ii + 1) as usize].min((r - ii + 1) as usize)
        };
        while i > k && i + k < n && s[i - k - 1] == s[i + k] {
            k += 1;
        }
        d2[i] = k;
        let end = ii + k as isize - 1;
        if end > r {
            l = ii - k as isize;
            r = end;
        }
    }

    let mut best_start = 0usize;
    let mut best_len = 1usize;
    for i in 0..n {
        let len1 = 2 * d1[i] - 1;
        if len1 > best_len {
            best_len = len1;
            best_start = i + 1 - d1[i];
        }
        let len2 = 2 * d2[i];
        if len2 > best_len {
            best_len = len2;
            best_start = i - d2[i];
        }
    }
    (best_start, best_len)
}
