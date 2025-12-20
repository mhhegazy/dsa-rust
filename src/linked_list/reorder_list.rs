use crate::linked_list::ListNode;

pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
    if head.is_none() || head.as_ref().unwrap().next.is_none() {
        return;
    }

    let mut len = 0;
    let mut curr = head.as_ref();
    while let Some(node) = curr {
        len += 1;
        curr = node.next.as_ref();
    }

    let mut curr_mut = head.as_mut();
    for _ in 0..(len - 1) / 2 {
        curr_mut = curr_mut.unwrap().next.as_mut();
    }

    let mut second_half = curr_mut.unwrap().next.take();
    let mut prev = None;
    while let Some(mut node) = second_half {
        let next = node.next.take();
        node.next = prev;
        prev = Some(node);
        second_half = next;
    }

    let mut first_ptr = head.take();
    let mut second_ptr = prev;
    let mut dummy = ListNode::new(0);
    let mut tail = &mut dummy;

    while first_ptr.is_some() || second_ptr.is_some() {
        if let Some(mut f_node) = first_ptr {
            first_ptr = f_node.next.take();
            tail.next = Some(f_node);
            tail = tail.next.as_mut().unwrap();
        }
        if let Some(mut s_node) = second_ptr {
            second_ptr = s_node.next.take();
            tail.next = Some(s_node);
            tail = tail.next.as_mut().unwrap();
        }
    }

    *head = dummy.next;
}

#[cfg(test)]
mod tests {
    use crate::linked_list::{form_slice, reorder_list::reorder_list, to_vec};

    #[test]
    fn case_1() {
        let mut list = form_slice(&[1, 2, 3, 4]);
        reorder_list(&mut list);
        assert_eq!(to_vec(list), vec![1, 4, 2, 3]);
    }
}
