mod cursor;
mod str_impl;

pub(crate) use cursor::{ByteRange, Cursor};

use std::ops::Range;

pub trait TextInput<'a>: Copy {
    type Slice: Clone + 'a;
    type Chunks: Iterator<Item = &'a str>;

    /// 入力全体が常に単一の連続 `&str` に収まる場合に `true` を返します。
    /// `chunks_from(0)` が返す先頭チャンクで全体を表せる実装のみ `true` にしてください。
    const IS_CONTIGUOUS: bool = false;

    /// 全体の UTF-8 バイト長を返します。
    fn len_bytes(self) -> usize;

    /// `byte_offset` の位置から末尾までの `&str` チャンク列を返します。
    /// 先頭の非空チャンクは `byte_offset` の位置から始まる必要があります。
    fn chunks_from(self, byte_offset: usize) -> Self::Chunks;

    /// 指定した UTF-8 バイト範囲のスライスを返します。
    fn slice_bytes(self, range: Range<usize>) -> Self::Slice;
}
