impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let s: String = s
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        
        let len = s.len();
        if len == 1 { 
            return true
        }

        for i in 0..len {
            if i >= len - 1 - i {
                break;
            }
            if s.chars().nth(i) != s.chars().nth(len - 1 - i) {
                println!("{:?} -- {:?}", s.chars().nth(i).unwrap(), s.chars().nth(len - 1 - i).unwrap());
                return false;
            }
        }
        true
    }
}
