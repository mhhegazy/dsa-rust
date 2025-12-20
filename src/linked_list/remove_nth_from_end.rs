use crate::linked_list::ListNode;

pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
    let mut len = 0;
    let mut cur = head.as_ref();
    while let Some(node) = cur {
        len += 1;
        cur = node.next.as_ref();
    }

    let mut dummy = Box::new(ListNode { val: 0, next: head });

    let mut cur = &mut dummy;
    for _ in 0..(len - n) {
        cur = cur.next.as_mut().unwrap();
    }

    let next = cur.next.as_mut().unwrap().next.take();
    cur.next = next;

    dummy.next
}

#[cfg(test)]
mod tests {
    use crate::linked_list::{form_slice, remove_nth_from_end::remove_nth_from_end, to_vec};

    #[test]
    fn case_1() {
        let list = form_slice(&[1, 2, 3, 4, 5]);
        assert_eq!(to_vec(remove_nth_from_end(list, 2)), vec![1, 2, 3, 5]);
    }
}
