use crate::linked_list::ListNode;

pub fn merge_two_lists(
    list1: Option<Box<ListNode>>,
    list2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let mut ptr1 = list1;
    let mut ptr2 = list2;

    let mut dummy = Box::new(ListNode::new(0));
    let mut tail = &mut dummy;

    while ptr1.is_some() && ptr2.is_some() {
        let take_l1 = ptr1.as_ref().unwrap().val <= ptr2.as_ref().unwrap().val;

        let node = if take_l1 {
            let mut n = ptr1.take().unwrap();
            ptr1 = n.next.take();
            n
        } else {
            let mut n = ptr2.take().unwrap();
            ptr2 = n.next.take();
            n
        };

        tail.next = Some(node);
        tail = tail.next.as_mut().unwrap();
    }

    tail.next = if ptr1.is_some() { ptr1 } else { ptr2 };

    dummy.next
}

#[cfg(test)]
mod tests {
    use crate::linked_list::{form_slice, merge_two_lists::merge_two_lists, to_vec};

    #[test]
    fn case_1() {
        let list_1 = form_slice(&[1, 2, 4]);
        let list_2 = form_slice(&[1, 3, 4]);
        assert_eq!(
            to_vec(merge_two_lists(list_1, list_2)),
            vec![1, 1, 2, 3, 4, 4]
        );
    }
}
