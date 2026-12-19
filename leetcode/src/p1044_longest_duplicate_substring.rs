//! LeetCode 1044. Longest Duplicate Substring (Hard)
//!
//! Build a suffix automaton for s; each state stores its end-position
//! occurrence count and the end position of one occurrence. Propagating
//! counts along suffix links yields every repeated substring, and the longest
//! one is the largest state length with occurrence count at least two.
//! Time O(n * alphabet) = O(n), space O(n).

pub struct Solution;

#[derive(Clone)]
struct State {
    len: usize,
    link: i32,
    next: [i32; 26],
    occ: i32,
    first_pos: usize,
}

impl Solution {
    pub fn longest_dup_substring(s: String) -> String {
        let bytes = s.as_bytes();
        let mut states: Vec<State> = Vec::with_capacity(2 * bytes.len() + 1);
        states.push(State {
            len: 0,
            link: -1,
            next: [-1; 26],
            occ: 0,
            first_pos: 0,
        });
        let mut last = 0usize;

        for (pos, &byte) in bytes.iter().enumerate() {
            let c = (byte - b'a') as usize;
            let cur_len = states[last].len + 1;
            let cur = states.len();
            states.push(State {
                len: cur_len,
                link: 0,
                next: [-1; 26],
                occ: 1,
                first_pos: pos,
            });

            let mut p = last as i32;
            while p != -1 && states[p as usize].next[c] == -1 {
                states[p as usize].next[c] = cur as i32;
                p = states[p as usize].link;
            }

            if p == -1 {
                states[cur].link = 0;
            } else {
                let q = states[p as usize].next[c] as usize;
                if states[p as usize].len + 1 == states[q].len {
                    states[cur].link = q as i32;
                } else {
                    let clone = states.len();
                    let clone_len = states[p as usize].len + 1;
                    let clone_state = State {
                        len: clone_len,
                        link: states[q].link,
                        next: states[q].next,
                        occ: 0,
                        first_pos: states[q].first_pos,
                    };
                    states.push(clone_state);

                    while p != -1 && states[p as usize].next[c] == q as i32 {
                        states[p as usize].next[c] = clone as i32;
                        p = states[p as usize].link;
                    }
                    states[q].link = clone as i32;
                    states[cur].link = clone as i32;
                }
            }
            last = cur;
        }

        // Counting sort states by length.
        let size = states.len();
        let max_len = bytes.len();
        let mut count = vec![0usize; max_len + 1];
        for state in &states {
            count[state.len] += 1;
        }
        for i in 1..=max_len {
            count[i] += count[i - 1];
        }
        let mut order = vec![0usize; size];
        for i in (0..size).rev() {
            let len = states[i].len;
            count[len] -= 1;
            order[count[len]] = i;
        }

        // Propagate occurrence counts from longer states to suffix links.
        for &v in order.iter().rev() {
            let link = states[v].link;
            if link >= 0 {
                let occ = states[v].occ;
                states[link as usize].occ += occ;
            }
        }

        let mut best_len = 0usize;
        let mut best_end = 0usize;
        for state in states.iter().skip(1) {
            if state.occ >= 2 && state.len > best_len {
                best_len = state.len;
                best_end = state.first_pos;
            }
        }

        if best_len == 0 {
            String::new()
        } else {
            s[best_end + 1 - best_len..=best_end].to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::longest_dup_substring("banana".into()), "ana");
        assert_eq!(Solution::longest_dup_substring("abcd".into()), "");
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::longest_dup_substring("aaaaa".into()), "aaaa");
        assert_eq!(Solution::longest_dup_substring("ababa".into()), "aba");
        assert_eq!(Solution::longest_dup_substring("aa".into()), "a");
        assert_eq!(Solution::longest_dup_substring("a".into()), "");
        assert_eq!(
            Solution::longest_dup_substring("abcabcabdabcabc".into()),
            "abcabc"
        );
    }
}
