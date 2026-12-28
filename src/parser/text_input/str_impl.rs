use std::ops::Range;

use super::TextInput;

impl<'a> TextInput<'a> for &'a str {
    type Slice = &'a str;
    type Chunks = std::iter::Once<&'a str>;

    const IS_CONTIGUOUS: bool = true;

    #[inline]
    fn len_bytes(self) -> usize {
        self.len()
    }

    #[inline]
    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        std::iter::once(&self[byte_offset..])
    }

    #[inline]
    fn slice_bytes(self, range: Range<usize>) -> Self::Slice {
        &self[range]
    }
}
