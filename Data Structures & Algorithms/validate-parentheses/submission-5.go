func isValid(s string) bool {
	lefts := map[rune]bool {'(': true, '[': true, '{': true}
	pair := map[rune]rune{
		')': '(',
		']': '[',
		'}': '{',
	}

	stack := []rune{}
	for _, r := range s {
		if lefts[r] {
			stack = append(stack, r)
		} else {
			l := len(stack)
			if l <= 0 {
				return false
			}
			if pair[r] == stack[l-1] {
				stack = stack[:l-1]
			} else {
				return false
			}
		}
	}
	if len(stack) == 0 {
		return true
	}
	return false
}
