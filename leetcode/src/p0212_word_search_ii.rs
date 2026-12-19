//! LeetCode 212. Word Search II (Hard)
//!
//! Insert all words into a trie, then DFS from every board cell while walking
//! the trie; matched words are collected at terminal nodes. Each cell is
//! marked visited by temporarily replacing its character.
//! Time: O(m * n * 4^L) worst case (bounded by trie size and word lengths),
//! Space: O(total characters in words + recursion depth).

pub struct Solution;

impl Solution {
    pub fn find_words(board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        let mut board = board;
        if board.is_empty() || board[0].is_empty() {
            return Vec::new();
        }
        let mut next: Vec<[usize; 26]> = vec![[usize::MAX; 26]];
        let mut terminal: Vec<Option<String>> = vec![None];
        for w in words {
            let mut node = 0usize;
            for b in w.bytes() {
                let c = (b - b'a') as usize;
                if next[node][c] == usize::MAX {
                    let idx = next.len();
                    next[node][c] = idx;
                    next.push([usize::MAX; 26]);
                    terminal.push(None);
                }
                node = next[node][c];
            }
            terminal[node] = Some(w);
        }
        let mut res = Vec::new();
        let (m, n) = (board.len(), board[0].len());
        for r in 0..m {
            for c in 0..n {
                Self::dfs(
                    r as isize,
                    c as isize,
                    0,
                    &mut board,
                    &next,
                    &mut terminal,
                    &mut res,
                );
            }
        }
        res
    }

    fn dfs(
        r: isize,
        c: isize,
        node: usize,
        board: &mut Vec<Vec<char>>,
        next: &[[usize; 26]],
        terminal: &mut [Option<String>],
        res: &mut Vec<String>,
    ) {
        let (m, n) = (board.len() as isize, board[0].len() as isize);
        if r < 0 || r >= m || c < 0 || c >= n {
            return;
        }
        let ch = board[r as usize][c as usize];
        if ch == '#' {
            return;
        }
        let cidx = (ch as u8 - b'a') as usize;
        let nxt = next[node][cidx];
        if nxt == usize::MAX {
            return;
        }
        if let Some(w) = terminal[nxt].take() {
            res.push(w);
        }
        board[r as usize][c as usize] = '#';
        for (dr, dc) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            Self::dfs(r + dr, c + dc, nxt, board, next, terminal, res);
        }
        board[r as usize][c as usize] = ch;
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        let board = vec![
            vec!['o', 'a', 'a', 'n'],
            vec!['e', 't', 'a', 'e'],
            vec!['i', 'h', 'k', 'r'],
            vec!['i', 'f', 'l', 'v'],
        ];
        let words = vec!["oath", "pea", "eat", "rain"]
            .into_iter()
            .map(String::from)
            .collect();
        let expected = vec!["eat".to_string(), "oath".to_string()];
        assert_eq!(sorted(Solution::find_words(board, words)), expected);
    }

    #[test]
    fn example_2() {
        let board = vec![vec!['a', 'b'], vec!['c', 'd']];
        let words = vec!["abcb"].into_iter().map(String::from).collect();
        assert!(Solution::find_words(board, words).is_empty());
    }

    #[test]
    fn edge_cases() {
        assert!(Solution::find_words(vec![], vec!["a".into()]).is_empty());
        let board = vec![vec!['a']];
        assert_eq!(
            Solution::find_words(board, vec!["a".into(), "aa".into()]),
            vec!["a".to_string()]
        );
        let board = vec![vec!['a', 'a']];
        assert_eq!(
            sorted(Solution::find_words(
                board,
                vec!["a".into(), "aa".into(), "aaa".into()]
            )),
            vec!["a".to_string(), "aa".to_string()]
        );
    }
}
