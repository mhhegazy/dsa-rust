use crate::linked_list::ListNode;

pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    let mut curr = head;

    while let Some(mut node) = curr {
        let next = node.next.take();
        node.next = prev;
        prev = Some(node);
        curr = next;
    }

    prev
}

#[cfg(test)]
mod tests {
    use crate::linked_list::{form_slice, reverse_list::reverse_list, to_vec};

    #[test]
    fn case_1() {
        let list = form_slice(&[1, 2, 3, 4, 5]);
        assert_eq!(to_vec(reverse_list(list)), vec![5, 4, 3, 2, 1]);
    }
}
