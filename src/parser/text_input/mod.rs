mod cursor;
mod location;
mod str_impl;

pub(crate) use cursor::Cursor;
use derive_getters::Getters;

use std::ops::Range;

pub use location::*;

#[derive(Getters, Clone, Debug, PartialEq, Eq)]
pub struct LocationContext {
    byte_range: Range<usize>,
    line_index: usize,
    line_byte_offset: usize,
}

impl LocationContext {
    pub(crate) fn new(
        byte_range: Range<usize>,
        line_index: usize,
        line_byte_offset: usize,
    ) -> Self {
        Self {
            byte_range,
            line_index,
            line_byte_offset,
        }
    }
}

pub trait TextInput<'a>: Copy + Utf8TextLen {
    type Slice: Clone + 'a;
    type Chunks: Iterator<Item = &'a str>;

    /// UTF-8 バイト長を返します。
    fn len_bytes(self) -> usize;

    /// 入力全体が常に単一の連続 `&str` に収まる場合に `true` を返します。
    /// `chunks_from(0)` が返す先頭チャンクで全体を表せる実装のみ `true` にしてください。
    const IS_CONTIGUOUS: bool = false;

    /// `byte_offset` の位置から末尾までの `&str` チャンク列を返します。
    /// 先頭の非空チャンクは `byte_offset` の位置から始まる必要があります。
    fn chunks_from(self, byte_offset: usize) -> Self::Chunks;

    /// location範囲のスライスを返します。
    fn slice_by_location(self, location_context: &LocationContext) -> Self::Slice;
}

pub trait SliceBytesTextInput<'a>: TextInput<'a> {
    /// 指定した UTF-8 バイト範囲のスライスを返します。
    fn slice_bytes(self, range: Range<usize>) -> Self::Slice;
}

pub trait Utf8TextLen: Copy {
    /// UTF-8 バイト長を返します。
    fn len_utf8(self) -> usize;
}

pub trait Utf16TextLen: Copy {
    /// UTF-16 text長を返します。
    fn len_utf16(self) -> usize;
}

pub trait Utf32TextLen: Copy {
    /// UTF-32 text長を返します。
    fn len_utf32(self) -> usize;
}

pub trait GraphemeTextLen: Copy {
    /// 書記素 text長を返します。
    fn len_grapheme(self) -> usize;
}

impl<'a, T> Utf8TextLen for T
where
    T: TextInput<'a>,
{
    #[inline]
    fn len_utf8(self) -> usize {
        self.len_bytes()
    }
}
