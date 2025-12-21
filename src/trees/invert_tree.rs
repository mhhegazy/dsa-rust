use std::cell::RefCell;
use std::rc::Rc;

use crate::trees::TreeNode;

pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
    if let Some(node) = root.as_ref() {
        let mut node_borrow = node.borrow_mut();

        let left = node_borrow.left.take();
        let right = node_borrow.right.take();

        node_borrow.left = invert_tree(right);
        node_borrow.right = invert_tree(left);
    }

    root
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to create a node wrapped in Rc/RefCell
    fn create_node(val: i32) -> Option<Rc<RefCell<TreeNode>>> {
        Some(Rc::new(RefCell::new(TreeNode::new(val))))
    }

    #[test]
    fn test_empty_tree() {
        assert_eq!(invert_tree(None), None);
    }

    #[test]
    fn test_single_node() {
        let root = create_node(1);
        let result = invert_tree(root.clone());
        assert_eq!(result, root);
    }

    #[test]
    fn test_simple_inversion() {
        /*
            Original:      Inverted:
               1              1
              / \            / \
             2   3          3   2
        */
        let root = create_node(1);
        let left = create_node(2);
        let right = create_node(3);

        root.as_ref().unwrap().borrow_mut().left = left;
        root.as_ref().unwrap().borrow_mut().right = right;

        let inverted = invert_tree(root);
        let binding = inverted.unwrap();
        let result_node = binding.borrow();

        assert_eq!(result_node.val, 1);
        assert_eq!(result_node.left.as_ref().unwrap().borrow().val, 3);
        assert_eq!(result_node.right.as_ref().unwrap().borrow().val, 2);
    }

    #[test]
    fn test_complex_tree() {
        /*
            Original:           Inverted:
                4                   4
              /   \               /   \
             2     7             7     2
            / \   / \           / \   / \
           1   3 6   9         9   6 3   1
        */
        let root = create_node(4);

        // Left subtree
        let n2 = create_node(2);
        n2.as_ref().unwrap().borrow_mut().left = create_node(1);
        n2.as_ref().unwrap().borrow_mut().right = create_node(3);

        // Right subtree
        let n7 = create_node(7);
        n7.as_ref().unwrap().borrow_mut().left = create_node(6);
        n7.as_ref().unwrap().borrow_mut().right = create_node(9);

        root.as_ref().unwrap().borrow_mut().left = n2;
        root.as_ref().unwrap().borrow_mut().right = n7;

        let inverted_root = invert_tree(root).unwrap();
        let root_borrow = inverted_root.borrow();

        // Check level 1
        let left_child = root_borrow.left.as_ref().unwrap().borrow();
        let right_child = root_borrow.right.as_ref().unwrap().borrow();
        assert_eq!(left_child.val, 7);
        assert_eq!(right_child.val, 2);

        // Check level 2 (deepest nodes)
        assert_eq!(left_child.left.as_ref().unwrap().borrow().val, 9);
        assert_eq!(left_child.right.as_ref().unwrap().borrow().val, 6);
        assert_eq!(right_child.left.as_ref().unwrap().borrow().val, 3);
        assert_eq!(right_child.right.as_ref().unwrap().borrow().val, 1);
    }
}
