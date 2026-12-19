//! LeetCode 943. Find the Shortest Superstring (Hard)
//!
//! Remove words contained in other words, compute maximal pairwise overlaps,
//! and run bitmask DP over permutations. Each DP entry keeps the shortest (then
//! lexicographically smallest) superstring for (used set, last word).
//! Time O(2^n * n^2 * L), space O(2^n * n * L) for n words of length L.

pub struct Solution;

fn overlap(a: &[char], b: &[char]) -> usize {
    for k in (1..=a.len().min(b.len())).rev() {
        if a[a.len() - k..] == b[..k] {
            return k;
        }
    }
    0
}

impl Solution {
    pub fn shortest_superstring(words: Vec<String>) -> String {
        let mut unique: Vec<String> = Vec::new();
        for word in words {
            if !unique.contains(&word) {
                unique.push(word);
            }
        }

        // Discard any word that is already a substring of another word.
        let filtered: Vec<String> = unique
            .iter()
            .enumerate()
            .filter(|&(i, word)| {
                !unique
                    .iter()
                    .enumerate()
                    .any(|(j, other)| i != j && other.contains(word.as_str()))
            })
            .map(|(_, word)| word.clone())
            .collect();

        let n = filtered.len();
        if n == 0 {
            return String::new();
        }
        if n == 1 {
            return filtered[0].clone();
        }

        let chars: Vec<Vec<char>> = filtered
            .iter()
            .map(|word| word.chars().collect())
            .collect();
        let mut ov = vec![vec![0usize; n]; n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    ov[i][j] = overlap(&chars[i], &chars[j]);
                }
            }
        }

        let full = 1usize << n;
        let mut dp: Vec<Option<String>> = vec![None; full * n];
        for i in 0..n {
            dp[(1 << i) * n + i] = Some(filtered[i].clone());
        }

        for mask in 1..full {
            for last in 0..n {
                if mask & (1 << last) == 0 {
                    continue;
                }
                let current = match dp[mask * n + last].clone() {
                    Some(value) => value,
                    None => continue,
                };
                for next in 0..n {
                    if mask & (1 << next) != 0 {
                        continue;
                    }
                    let mut candidate = current.clone();
                    for &ch in &chars[next][ov[last][next]..] {
                        candidate.push(ch);
                    }
                    let next_mask = mask | (1 << next);
                    let idx = next_mask * n + next;
                    let replace = match &dp[idx] {
                        None => true,
                        Some(existing) => {
                            candidate.len() < existing.len()
                                || (candidate.len() == existing.len() && candidate < *existing)
                        }
                    };
                    if replace {
                        dp[idx] = Some(candidate);
                    }
                }
            }
        }

        let mut best: Option<String> = None;
        let all = full - 1;
        for last in 0..n {
            let candidate = match dp[all * n + last].take() {
                Some(value) => value,
                None => continue,
            };
            best = Some(match best {
                None => candidate,
                Some(current) => {
                    if candidate.len() < current.len()
                        || (candidate.len() == current.len() && candidate < current)
                    {
                        candidate
                    } else {
                        current
                    }
                }
            });
        }
        best.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn leetcode_examples() {
        let result = Solution::shortest_superstring(words(&["alex", "loves", "leetcode"]));
        assert_eq!(result, "alexleetcodeloves");
        assert_eq!(result.len(), 17);

        let result = Solution::shortest_superstring(words(&[
            "catg", "ctaagt", "gcta", "ttca", "atgcatc",
        ]));
        assert_eq!(result, "gctaagttcatgcatc");
        assert_eq!(result.len(), 16);
    }

    #[test]
    fn contained_duplicate_and_single_words() {
        assert_eq!(
            Solution::shortest_superstring(words(&["ab", "b", "abc", "bc"])),
            "abc"
        );
        assert_eq!(Solution::shortest_superstring(words(&["a", "a"])), "a");
        assert_eq!(Solution::shortest_superstring(words(&["single"])), "single");
        assert_eq!(Solution::shortest_superstring(Vec::new()), "");
    }
}
