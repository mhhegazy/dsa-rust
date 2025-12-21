use std::collections::VecDeque;
use std::{cell::RefCell, rc::Rc};

use crate::trees::TreeNode;

// iterative approach BFS
pub fn max_depth_tabulation_bfs(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    let root = match root {
        None => return 0,
        Some(node) => node,
    };

    let mut queue = VecDeque::new();
    queue.push_back(root);
    let mut depth = 0;

    while !queue.is_empty() {
        depth += 1;

        let level_size = queue.len();

        for _ in 0..level_size {
            if let Some(node) = queue.pop_front() {
                let node_ref = node.borrow();

                if let Some(left) = node_ref.left.clone() {
                    queue.push_back(left);
                }
                if let Some(right) = node_ref.right.clone() {
                    queue.push_back(right);
                }
            }
        }
    }

    depth
}

pub fn max_depth_tabulation_dfs(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    let root_node = match root {
        None => return 0,
        Some(node) => node,
    };

    let mut max_depth = 0;
    let mut stack = vec![(root_node, 1)];

    while let Some((node, current_depth)) = stack.pop() {
        max_depth = max_depth.max(current_depth);

        let node_ref = node.borrow();

        if let Some(right) = node_ref.right.clone() {
            stack.push((right, current_depth + 1));
        }
        if let Some(left) = node_ref.left.clone() {
            stack.push((left, current_depth + 1));
        }
    }

    max_depth
}

pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    match root {
        None => 0,
        Some(node) => {
            let node_ref = node.borrow();
            let left_depth = max_depth(node_ref.left.clone());
            let right_depth = max_depth(node_ref.right.clone());
            1 + left_depth.max(right_depth)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    // Helper function to build a tree from a LeetCode-style vector
    fn to_tree(elements: Vec<Option<i32>>) -> Option<Rc<RefCell<TreeNode>>> {
        if elements.is_empty() || elements[0].is_none() {
            return None;
        }

        let root = Rc::new(RefCell::new(TreeNode::new(elements[0].unwrap())));
        let mut queue = VecDeque::new();
        queue.push_back(Rc::clone(&root));

        let mut i = 1;
        while i < elements.len() {
            if let Some(node) = queue.pop_front() {
                // Left Child
                if i < elements.len() {
                    if let Some(val) = elements[i] {
                        let left_node = Rc::new(RefCell::new(TreeNode::new(val)));
                        node.borrow_mut().left = Some(Rc::clone(&left_node));
                        queue.push_back(left_node);
                    }
                    i += 1;
                }
                // Right Child
                if i < elements.len() {
                    if let Some(val) = elements[i] {
                        let right_node = Rc::new(RefCell::new(TreeNode::new(val)));
                        node.borrow_mut().right = Some(Rc::clone(&right_node));
                        queue.push_back(right_node);
                    }
                    i += 1;
                }
            }
        }
        Some(root)
    }

    #[test]
    fn test_example_1() {
        // root = [3,9,20,null,null,15,7]
        let root = to_tree(vec![
            Some(3),
            Some(9),
            Some(20),
            None,
            None,
            Some(15),
            Some(7),
        ]);
        assert_eq!(max_depth(root), 3);
    }

    #[test]
    fn test_example_2() {
        // root = [1,null,2]
        let root = to_tree(vec![Some(1), None, Some(2)]);
        assert_eq!(max_depth(root), 2);
    }

    #[test]
    fn test_empty_tree() {
        let root = to_tree(vec![]);
        assert_eq!(max_depth(root), 0);
    }

    #[test]
    fn test_single_node() {
        let root = to_tree(vec![Some(1)]);
        assert_eq!(max_depth(root), 1);
    }

    #[test]
    fn test_skewed_tree() {
        // 1 -> 2 -> 3 -> 4 (all left)
        let root = to_tree(vec![Some(1), Some(2), None, Some(3), None, Some(4)]);
        assert_eq!(max_depth(root), 4);
    }
}
