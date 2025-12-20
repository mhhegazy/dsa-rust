#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub fn form_slice(a: &[i32]) -> Option<Box<ListNode>> {
    if a.is_empty() {
        return None;
    }

    let mut head = Box::new(ListNode::new(a[0]));
    let mut prev = &mut head;

    for &val in &a[1..] {
        prev.next = Some(Box::new(ListNode::new(val)));
        prev = prev.next.as_mut().unwrap();
    }

    Some(head)
}
pub fn to_vec(head: Option<Box<ListNode>>) -> Vec<i32> {
    let mut slice = vec![];
    let mut curr = head;
    while let Some(node) = curr {
        slice.push(node.val);
        curr = node.next; // move to next
    }
    slice
}

pub mod has_cycle;
pub mod merge_k_lists;
pub mod merge_two_lists;
pub mod remove_nth_from_end;
pub mod reorder_list;
pub mod reverse_list;

#[cfg(test)]
mod tests {
    use crate::linked_list::{form_slice, to_vec};

    #[test]
    fn case_1() {
        let list = form_slice(&[1, 2, 3, 4, 5]);
        println!("{:?}", list);
        assert_eq!(vec![1, 2, 3, 4, 5], to_vec(list));
    }
}
