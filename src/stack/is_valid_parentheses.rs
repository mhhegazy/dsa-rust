pub fn is_valid_parentheses(s: String) -> bool {
    let mut stack = vec![];
    for char in s.chars() {
        match char {
            '{' => {
                stack.push('{');
            }
            '[' => {
                stack.push('[');
            }
            '(' => {
                stack.push('(');
            }
            ')' => {
                if let Some('(') = stack.pop() {
                } else {
                    return false;
                }
            }
            ']' => {
                if let Some('[') = stack.pop() {
                } else {
                    return false;
                }
            }
            '}' => {
                if let Some('{') = stack.pop() {
                } else {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.len() == 0
}

#[cfg(test)]
mod tests {
    use crate::stack::is_valid_parentheses::is_valid_parentheses;

    #[test]
    fn case_1() {
        assert_eq!(is_valid_parentheses("[]".into()), true);
        assert_eq!(is_valid_parentheses("([{}])".into()), true);
        assert_eq!(is_valid_parentheses("[(])".into()), false);
        assert_eq!(is_valid_parentheses("])".into()), false);
    }
}
