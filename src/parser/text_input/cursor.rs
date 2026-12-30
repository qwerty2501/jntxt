use std::fmt;

use winnow::stream::{Needed, Offset, SliceLen, Stream, StreamIsPartial};

use crate::text_input::LocationContext;

use super::TextInput;

impl SliceLen for LocationContext {
    #[inline]
    fn slice_len(&self) -> usize {
        self.byte_range().len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CursorCheckpoint(usize);

impl Offset for CursorCheckpoint {
    #[inline]
    fn offset_from(&self, start: &Self) -> usize {
        self.0 - start.0
    }
}

pub(crate) struct Cursor<'a, T: TextInput<'a>> {
    input: T,
    chunks: T::Chunks,
    chunk_base: &'a str,
    remaining: &'a str,
    chunk_start: usize,
    pos: usize,
    total_len: usize,
    line_index: usize,
    line_byte_offset: usize,
}

impl<'a, T: TextInput<'a>> fmt::Debug for Cursor<'a, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cursor")
            .field("pos", &self.pos)
            .field("total_len", &self.total_len)
            .field("remaining", &self.remaining)
            .finish()
    }
}

impl<'a, T: TextInput<'a>> Cursor<'a, T> {
    #[inline]
    pub(crate) fn new(input: T) -> Self {
        let total_len = input.len_utf8();
        let mut chunks = input.chunks_from(0);
        let chunk = loop {
            match chunks.next() {
                Some("") => continue,
                Some(c) => break c,
                None => break "",
            }
        };
        Self {
            input,
            chunks,
            chunk_base: chunk,
            remaining: chunk,
            chunk_start: 0,
            pos: 0,
            total_len,
            line_index: 0,
            line_byte_offset: 0,
        }
    }

    #[inline(always)]
    fn current_pos(&self) -> usize {
        if T::IS_CONTIGUOUS {
            self.total_len - self.remaining.len()
        } else {
            self.pos
        }
    }

    #[cold]
    fn advance_chunk(&mut self) -> bool {
        debug_assert!(!T::IS_CONTIGUOUS);
        loop {
            match self.chunks.next() {
                Some("") => continue,
                Some(next) => {
                    self.chunk_start = self.pos;
                    self.chunk_base = next;
                    self.remaining = next;
                    return true;
                }
                None => {
                    self.chunk_base = "";
                    self.remaining = "";
                    return false;
                }
            }
        }
    }

    #[cold]
    fn next_token_slow(&mut self) -> Option<char> {
        if T::IS_CONTIGUOUS || !self.advance_chunk() {
            return None;
        }
        let mut chars = self.remaining.chars();
        let ch = chars.next()?;
        let rest = chars.as_str();
        self.pos += self.remaining.len() - rest.len();
        self.remaining = rest;
        Some(ch)
    }

    #[cold]
    fn peek_token_slow(&self) -> Option<char> {
        if T::IS_CONTIGUOUS || self.pos >= self.total_len {
            return None;
        }
        for chunk in self.input.chunks_from(self.pos) {
            if let Some(ch) = chunk.chars().next() {
                return Some(ch);
            }
        }
        None
    }

    #[inline(always)]
    fn advance_bytes(&mut self, mut len: usize) {
        if len <= self.remaining.len() {
            if !T::IS_CONTIGUOUS {
                self.pos += len;
            }
            self.remaining = &self.remaining[len..];
            return;
        }
        if T::IS_CONTIGUOUS {
            self.remaining = "";
            return;
        }
        self.advance_bytes_slow(&mut len);
    }

    #[cold]
    fn advance_bytes_slow(&mut self, remaining: &mut usize) {
        let avail = self.remaining.len();
        *remaining -= avail;
        self.pos += avail;
        self.remaining = "";
        while *remaining > 0 {
            if !self.advance_chunk() {
                break;
            }
            let avail = self.remaining.len();
            if *remaining <= avail {
                self.pos += *remaining;
                self.remaining = &self.remaining[*remaining..];
                return;
            }
            *remaining -= avail;
            self.pos += avail;
            self.remaining = "";
        }
    }

    #[inline(always)]
    fn reset_to(&mut self, offset: usize) {
        if T::IS_CONTIGUOUS {
            self.remaining = &self.chunk_base[offset..];
            return;
        }
        let chunk_end = self.chunk_start + self.chunk_base.len();
        if offset >= self.chunk_start && offset <= chunk_end {
            self.pos = offset;
            self.remaining = &self.chunk_base[offset - self.chunk_start..];
        } else {
            self.reset_to_slow(offset);
        }
    }

    #[cold]
    fn reset_to_slow(&mut self, offset: usize) {
        self.chunks = self.input.chunks_from(offset);
        self.pos = offset;
        self.chunk_start = offset;
        self.chunk_base = "";
        self.remaining = "";
        let _ = self.advance_chunk();
    }

    #[cold]
    fn offset_for_slow<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(char) -> bool,
    {
        let mut base = self.remaining.len();
        for chunk in self.input.chunks_from(self.pos + base) {
            for (offset, ch) in chunk.char_indices() {
                if predicate(ch) {
                    return Some(base + offset);
                }
            }
            base += chunk.len();
        }
        None
    }

    #[inline]
    pub fn new_line(&mut self) {
        self.line_index += 1;
        self.line_byte_offset = self.current_pos()
    }
}

impl<'a, T: TextInput<'a>> Offset<CursorCheckpoint> for Cursor<'a, T> {
    #[inline(always)]
    fn offset_from(&self, start: &CursorCheckpoint) -> usize {
        self.current_pos() - start.0
    }
}

pub(crate) struct CursorCharIndices<'a, T: TextInput<'a>> {
    input: T,
    chars: std::str::CharIndices<'a>,
    chunk_offset: usize,
    current_chunk_len: usize,
    next_abs_offset: usize,
    chunks: Option<T::Chunks>,
    done: bool,
}

impl<'a, T: TextInput<'a>> CursorCharIndices<'a, T> {
    #[cold]
    fn next_chunk_item(&mut self) -> Option<(usize, char)> {
        loop {
            let chunks = self
                .chunks
                .get_or_insert_with(|| self.input.chunks_from(self.next_abs_offset));
            match chunks.next() {
                Some("") => continue,
                Some(next) => {
                    self.chunk_offset += self.current_chunk_len;
                    self.current_chunk_len = next.len();
                    self.next_abs_offset += next.len();
                    self.chars = next.char_indices();
                    if let Some((idx, ch)) = self.chars.next() {
                        return Some((self.chunk_offset + idx, ch));
                    }
                }
                None => {
                    self.done = true;
                    return None;
                }
            }
        }
    }
}

impl<'a, T: TextInput<'a>> Iterator for CursorCharIndices<'a, T> {
    type Item = (usize, char);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if let Some((idx, ch)) = self.chars.next() {
            return if T::IS_CONTIGUOUS {
                Some((idx, ch))
            } else {
                Some((self.chunk_offset + idx, ch))
            };
        }
        if T::IS_CONTIGUOUS || self.done {
            return None;
        }
        self.next_chunk_item()
    }
}

impl<'a, T: TextInput<'a>> Stream for Cursor<'a, T> {
    type Token = char;
    type Slice = LocationContext;
    type IterOffsets = CursorCharIndices<'a, T>;
    type Checkpoint = CursorCheckpoint;

    #[inline(always)]
    fn iter_offsets(&self) -> Self::IterOffsets {
        let chunk = self.remaining;
        let cur_pos = self.current_pos();
        let next_abs_offset = cur_pos + chunk.len();
        CursorCharIndices {
            input: self.input,
            chars: chunk.char_indices(),
            chunk_offset: 0,
            current_chunk_len: chunk.len(),
            next_abs_offset,
            chunks: None,
            done: T::IS_CONTIGUOUS || cur_pos >= self.total_len,
        }
    }

    #[inline(always)]
    fn eof_offset(&self) -> usize {
        if T::IS_CONTIGUOUS {
            self.remaining.len()
        } else {
            self.total_len - self.pos
        }
    }

    #[inline(always)]
    fn next_token(&mut self) -> Option<Self::Token> {
        let mut chars = self.remaining.chars();
        if let Some(ch) = chars.next() {
            let rest = chars.as_str();
            if !T::IS_CONTIGUOUS {
                self.pos += self.remaining.len() - rest.len();
            }
            self.remaining = rest;
            return Some(ch);
        }
        if T::IS_CONTIGUOUS {
            None
        } else {
            self.next_token_slow()
        }
    }

    #[inline(always)]
    fn peek_token(&self) -> Option<Self::Token> {
        if let Some(ch) = self.remaining.chars().next() {
            return Some(ch);
        }
        if T::IS_CONTIGUOUS {
            None
        } else {
            self.peek_token_slow()
        }
    }

    #[inline(always)]
    fn offset_for<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Token) -> bool,
    {
        for (offset, ch) in self.remaining.char_indices() {
            if predicate(ch) {
                return Some(offset);
            }
        }
        if T::IS_CONTIGUOUS || self.pos + self.remaining.len() >= self.total_len {
            return None;
        }
        self.offset_for_slow(predicate)
    }

    #[inline]
    fn offset_at(&self, tokens: usize) -> Result<usize, Needed> {
        if tokens == 0 {
            return Ok(0);
        }
        let mut iter = self.iter_offsets();
        let mut last = None;
        for count in 0..tokens {
            match iter.next() {
                Some(pair) => last = Some(pair),
                None => return Err(Needed::new(tokens - count)),
            }
        }
        if let Some((next_off, _)) = iter.next() {
            Ok(next_off)
        } else {
            let (off, ch) = last.unwrap();
            Ok(off + ch.len_utf8())
        }
    }

    #[inline(always)]
    fn next_slice(&mut self, offset: usize) -> Self::Slice {
        let start = self.current_pos();
        self.advance_bytes(offset);
        LocationContext::new(
            start..self.current_pos(),
            self.line_index,
            self.line_byte_offset,
        )
    }

    #[inline(always)]
    unsafe fn next_slice_unchecked(&mut self, offset: usize) -> Self::Slice {
        let start = self.current_pos();
        if offset <= self.remaining.len() {
            if !T::IS_CONTIGUOUS {
                self.pos += offset;
            }
            // SAFETY: caller guarantees `offset` is in bounds and on a UTF-8 boundary.
            self.remaining = unsafe { self.remaining.get_unchecked(offset..) };
            return LocationContext::new(
                start..(start + offset),
                self.line_index,
                self.line_byte_offset,
            );
        }
        let mut rem = offset;
        self.advance_bytes_slow(&mut rem);
        LocationContext::new(
            start..self.current_pos(),
            self.line_index,
            self.line_byte_offset,
        )
    }

    #[inline(always)]
    fn peek_slice(&self, offset: usize) -> Self::Slice {
        let start = self.current_pos();
        LocationContext::new(
            start..(start + offset).min(self.total_len),
            self.line_index,
            self.line_byte_offset,
        )
    }

    #[inline(always)]
    fn checkpoint(&self) -> Self::Checkpoint {
        CursorCheckpoint(self.current_pos())
    }

    #[inline(always)]
    fn reset(&mut self, checkpoint: &Self::Checkpoint) {
        self.reset_to(checkpoint.0);
    }

    fn trace(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Cursor(pos={}, len={})",
            self.current_pos(),
            self.total_len
        )
    }
}

impl<'a, T: TextInput<'a>> StreamIsPartial for Cursor<'a, T> {
    type PartialState = ();

    #[inline]
    fn complete(&mut self) -> Self::PartialState {}

    #[inline]
    fn restore_partial(&mut self, _state: Self::PartialState) {}

    #[inline]
    fn is_partial_supported() -> bool {
        false
    }
}
