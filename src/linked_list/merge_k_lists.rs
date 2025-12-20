use crate::linked_list::ListNode;

pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
    if lists.is_empty() {
        return None;
    }

    let len = lists.len();
    partition(&mut lists, 0, len - 1)
}

fn partition(
    lists: &mut Vec<Option<Box<ListNode>>>,
    start: usize,
    end: usize,
) -> Option<Box<ListNode>> {
    if start == end {
        return lists[start].take();
    }

    let mid = start + (end - start) / 2;
    let left = partition(lists, start, mid);
    let right = partition(lists, mid + 1, end);

    merge_two_lists(left, right)
}

fn merge_two_lists(
    mut l1: Option<Box<ListNode>>,
    mut l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode::new(0));
    let mut tail = &mut dummy;

    while l1.is_some() && l2.is_some() {
        if l1.as_ref().unwrap().val < l2.as_ref().unwrap().val {
            let mut node = l1.take().unwrap();
            l1 = node.next.take();
            tail.next = Some(node);
        } else {
            let mut node = l2.take().unwrap();
            l2 = node.next.take();
            tail.next = Some(node);
        }
        tail = tail.next.as_mut().unwrap();
    }

    tail.next = l1.or(l2);
    dummy.next
}

#[cfg(test)]
mod tests {
    use crate::linked_list::merge_k_lists::merge_k_lists;

    use super::*;

    fn to_list(vec: Vec<i32>) -> Option<Box<ListNode>> {
        let mut head = None;
        for &val in vec.iter().rev() {
            let mut node = ListNode::new(val);
            node.next = head;
            head = Some(Box::new(node));
        }
        head
    }

    fn to_vec(mut list: Option<Box<ListNode>>) -> Vec<i32> {
        let mut res = Vec::new();
        while let Some(node) = list {
            res.push(node.val);
            list = node.next;
        }
        res
    }

    #[test]
    fn test_merge_k_lists() {
        let lists = vec![
            to_list(vec![1, 4, 5]),
            to_list(vec![1, 3, 4]),
            to_list(vec![2, 6]),
        ];
        let result = merge_k_lists(lists);
        assert_eq!(to_vec(result), vec![1, 1, 2, 3, 4, 4, 5, 6]);
    }

    #[test]
    fn test_empty_vec() {
        assert_eq!(to_vec(merge_k_lists(vec![])), Vec::<i32>::new());
    }
}
