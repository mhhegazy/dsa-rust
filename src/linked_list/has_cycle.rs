use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Rc<RefCell<ListNode>>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Rc<RefCell<ListNode>> {
        Rc::new(RefCell::new(ListNode { val, next: None }))
    }
}
pub fn has_cycle(head: Option<Rc<RefCell<ListNode>>>) -> bool {
    let mut slow = head.clone();
    let mut fast = head;

    while let (Some(s), Some(f)) = (slow.clone(), fast.clone()) {
        slow = s.borrow().next.clone();
        let next = f.borrow().next.clone();

        fast = match next {
            Some(n) => n.borrow().next.clone(),
            None => return false,
        };

        if let (Some(s), Some(f)) = (&slow, &fast) {
            if Rc::ptr_eq(s, f) {
                return true;
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::linked_list::has_cycle::{ListNode, has_cycle};

    #[test]
    fn case_1() {
        let cn1 = ListNode::new(1);
        let cn2 = ListNode::new(2);
        let cn3 = ListNode::new(3);

        cn1.borrow_mut().next = Some(cn2.clone());
        cn2.borrow_mut().next = Some(cn3.clone());
        cn3.borrow_mut().next = Some(cn1.clone()); // cycle

        let ncn1 = ListNode::new(1);
        let ncn2 = ListNode::new(2);
        let ncn3 = ListNode::new(3);

        ncn1.borrow_mut().next = Some(ncn2.clone());
        ncn1.borrow_mut().next = Some(ncn3.clone());

        assert_eq!(has_cycle(Some(cn1)), true);
        assert_eq!(has_cycle(Some(ncn1)), false);
    }
}
