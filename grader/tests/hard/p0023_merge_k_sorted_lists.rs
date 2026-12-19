#[cfg(test)]
mod tests {
    use super::*;
    fn from_vec(v: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &x in v.iter().rev() {
            head = Some(Box::new(ListNode { val: x, next: head }));
        }
        head
    }
    fn to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = node.next;
        }
        out
    }
    #[test]
    fn example() {
        let lists = vec![
            from_vec(& [1, 4, 5]), from_vec(& [1, 3, 4]), from_vec(& [2, 6]),
        ];
        assert_eq!(to_vec(Solution::merge_k_lists(lists)), vec![1, 1, 2, 3, 4, 4, 5, 6]);
    }
    #[test]
    fn edge_cases() {
        assert_eq!(to_vec(Solution::merge_k_lists(vec![])), Vec::< i32 >::new());
        assert_eq!(
            to_vec(Solution::merge_k_lists(vec![None, None])), Vec::< i32 >::new()
        );
        assert_eq!(
            to_vec(Solution::merge_k_lists(vec![from_vec(& [- 2, 0, 7])])), vec![- 2, 0,
            7]
        );
        let lists = vec![
            None, from_vec(& [5]), from_vec(& [- 1, 3]), None, from_vec(& [3, 9]),
        ];
        assert_eq!(to_vec(Solution::merge_k_lists(lists)), vec![- 1, 3, 3, 5, 9]);
    }
}
