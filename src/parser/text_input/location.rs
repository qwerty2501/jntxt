use std::{
    marker::PhantomData,
    ops::{Deref, DerefMut, Range},
};

use crate::{
    TextInput,
    text_input::{GraphemeTextLen, SliceBytesTextInput, Utf8TextLen, Utf16TextLen, Utf32TextLen},
};

#[derive(Clone)]
pub struct LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
{
    line_index: usize,
    offset: usize,
    input: I::Slice,
    input_start: I,
    input_line_start: I::Slice,
    _i: PhantomData<&'i ()>,
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: Utf8TextLen,
{
    pub fn new(input: I) -> Self {
        let slice = input.slice_bytes(0..input.len_utf8());
        Self {
            line_index: Default::default(),
            offset: 0,
            input: slice,
            input_start: input,
            input_line_start: slice,
            _i: PhantomData,
        }
    }

    fn inner_new(
        input_start: I,
        input: I::Slice,
        input_line_start: I::Slice,
        line_index: usize,
        offset: usize,
    ) -> Self {
        Self {
            line_index,
            offset,
            input,
            input_start,
            input_line_start,
            _i: PhantomData,
        }
    }

    pub fn line_index(&self) -> usize {
        self.line_index
    }

    pub fn byte_line_range(&self) -> Range<usize> {
        let offset = self.offset - self.input_line_start.len_utf8();
        Range {
            start: offset,
            end: self.input.len_utf8() - offset,
        }
    }

    pub fn input(&self) -> I::Slice {
        self.input
    }
    pub fn byte_range(&self) -> Range<usize> {
        Range {
            start: self.offset,
            end: self.offset + self.input.len_utf8(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf16TextLen,
    I::Slice: Utf16TextLen + Utf8TextLen,
{
    pub fn utf16_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(self.input_line_start.len_utf8()..self.offset)
            .len_utf16();
        Range {
            start: offset,
            end: offset + self.input.len_utf16(),
        }
    }
    pub fn utf16_range(&self) -> Range<usize> {
        let offset = self.input_start.slice_bytes(0..self.offset).len_utf16();
        Range {
            start: offset,
            end: offset + self.input.len_utf16(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf32TextLen,
    I::Slice: Utf32TextLen + Utf8TextLen,
{
    pub fn utf32_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(self.input_line_start.len_utf8()..self.offset)
            .len_utf32();
        Range {
            start: offset,
            end: offset + self.input.len_utf32(),
        }
    }
    pub fn utf32_range(&self) -> Range<usize> {
        let offset = self.input_start.slice_bytes(0..self.offset).len_utf32();
        Range {
            start: offset,
            end: offset + self.input.len_utf32(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + GraphemeTextLen,
    I::Slice: GraphemeTextLen + Utf8TextLen,
{
    pub fn grapheme_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(self.input_line_start.len_utf8()..self.offset)
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input.len_grapheme(),
        }
    }
    pub fn grapheme_range(&self) -> Range<usize> {
        let offset = self.input_start.slice_bytes(0..self.offset).len_grapheme();
        Range {
            start: offset,
            end: offset + self.input.len_grapheme(),
        }
    }
}

impl<'i, I> Deref for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
{
    type Target = I::Slice;
    fn deref(&self) -> &Self::Target {
        &self.input
    }
}

impl<'i, I> DerefMut for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.input
    }
}

impl<'i, I> Copy for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: TextInput<'i>,
{
}

impl<'i, I> TextInput<'i> for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + 'i,
    I::Slice: TextInput<'i>,
{
    type Slice = LocatedSpan<'i, I>;
    type Chunks = <I::Slice as TextInput<'i>>::Chunks;
    fn len_bytes(self) -> usize {
        self.input.len_bytes()
    }
    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        self.input.chunks_from(byte_offset)
    }
    fn slice_by_location(self, location_context: &super::LocationContext) -> Self::Slice {
        Self::inner_new(
            self.input_start,
            self.input_start
                .slice_bytes(location_context.byte_range.clone()),
            self.input_start
                .slice_bytes(0..location_context.line_byte_offset),
            location_context.line_index,
            location_context.byte_range.start,
        )
    }
}
