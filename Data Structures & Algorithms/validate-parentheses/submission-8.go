func isValid(s string) bool {
	pair := map[rune]rune{
		')': '(',
		']': '[',
		'}': '{',
	}

	stack := []rune{}
	for _, r := range s {
		want, ok := pair[r]
		if !ok {
			stack = append(stack, r)
		} else {
			l := len(stack)
			if l == 0 {
				return false
			}
			if want == stack[l-1] {
				stack = stack[:l-1]
			} else {
				return false
			}
		}
	}
	return len(stack) == 0
}
