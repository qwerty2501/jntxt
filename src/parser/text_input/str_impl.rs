use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::text_input::{
    GraphemeTextLen, LocationContext, SliceBytesTextInput, Utf8TextLen, Utf16TextLen, Utf32TextLen,
};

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
    fn slice_by_location(self, location_context: &LocationContext) -> Self::Slice {
        self.slice_bytes(location_context.byte_range().clone())
    }
}

impl<'a> SliceBytesTextInput<'a> for &'a str {
    fn slice_bytes(self, range: Range<usize>) -> Self::Slice {
        &self[range]
    }
}

impl Utf16TextLen for &str {
    #[inline]
    fn len_utf16(self) -> usize {
        self.encode_utf16().count()
    }
}

impl Utf32TextLen for &str {
    #[inline]
    fn len_utf32(self) -> usize {
        self.chars().count()
    }
}

impl GraphemeTextLen for &str {
    #[inline]
    fn len_grapheme(self) -> usize {
        self.graphemes(true).count()
    }
}
