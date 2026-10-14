impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        
        let chrs: Vec<char> = s
            .chars()
            .filter(|c| c.is_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();

        let mut l = 0;
        let mut r = chrs.len().saturating_sub(1);

        while l < r {
            if chrs[l] != chrs[r] {
                return false;
            }
            l += 1;
            r -= 1;
        }
        true
    }
}
