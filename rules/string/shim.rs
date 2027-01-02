// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Modifies a std::string, which ends with its terminator.
pub trait StringChars {
    fn append_chars(&mut self, chars: &[i8]);

    // Replaces up to n characters, from pos.
    fn replace_chars(&mut self, pos: usize, n: usize, chars: &[i8]);

    // Moves the string, which is left empty.
    fn take_chars(&mut self) -> Self;
}

impl StringChars for Vec<i8> {
    fn append_chars(&mut self, chars: &[i8]) {
        self.pop();
        self.extend_from_slice(chars);
        self.push(0);
    }

    fn replace_chars(&mut self, pos: usize, n: usize, chars: &[i8]) {
        let end = std::cmp::min(pos + n, self.len().saturating_sub(1));
        self.splice(pos..end, chars.iter().copied());
    }

    fn take_chars(&mut self) -> Self {
        std::mem::replace(self, vec![0])
    }
}
