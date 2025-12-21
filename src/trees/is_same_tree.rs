use std::{cell::RefCell, rc::Rc};

use crate::trees::TreeNode;

pub fn is_same_tree(p: Option<Rc<RefCell<TreeNode>>>, q: Option<Rc<RefCell<TreeNode>>>) -> bool {
    match (p, q) {
        (None, None) => true,

        (Some(p_node), Some(q_node)) => {
            let p_ref = p_node.borrow();
            let q_ref = q_node.borrow();

            p_ref.val == q_ref.val
                && is_same_tree(p_ref.left.clone(), q_ref.left.clone())
                && is_same_tree(p_ref.right.clone(), q_ref.right.clone())
        }

        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(
        val: i32,
        left: Option<Rc<RefCell<TreeNode>>>,
        right: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
    }

    #[test]
    fn test_identical_trees() {
        // Tree p: [1, 2, 3]
        let p = node(1, node(2, None, None), node(3, None, None));
        // Tree q: [1, 2, 3]
        let q = node(1, node(2, None, None), node(3, None, None));
        assert!(is_same_tree(p, q));
    }

    #[test]
    fn test_different_structure() {
        // Tree p: [1, 2]
        let p = node(1, node(2, None, None), None);
        // Tree q: [1, null, 2]
        let q = node(1, None, node(2, None, None));
        assert!(!is_same_tree(p, q));
    }

    #[test]
    fn test_different_values() {
        // Tree p: [1, 2, 1]
        let p = node(1, node(2, None, None), node(1, None, None));
        // Tree q: [1, 1, 2]
        let q = node(1, node(1, None, None), node(2, None, None));
        assert!(!is_same_tree(p, q));
    }

    #[test]
    fn test_empty_trees() {
        assert!(is_same_tree(None, None));
    }
}
