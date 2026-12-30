use std::{
    marker::PhantomData,
    ops::{Deref, DerefMut, Range},
};

use crate::{
    TextInput,
    text_input::{GraphemeTextLen, SliceBytesTextInput, Utf8TextLen, Utf16TextLen, Utf32TextLen},
};

pub trait ByteLocation {
    fn byte_offset(&self) -> usize;
    fn byte_end(&self) -> usize;
    fn byte_range(&self) -> Range<usize>;
}

#[derive(Clone)]
pub struct LocatedSpan<'i, I> {
    offset: usize,
    input: I,
    _i: PhantomData<&'i ()>,
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
{
    #[inline]
    pub fn new(input: I) -> Self {
        Self::inner_new(input, 0)
    }

    #[inline]
    fn inner_new(input: I, offset: usize) -> Self {
        Self {
            input,
            offset,
            _i: PhantomData,
        }
    }

    pub fn input(&self) -> I {
        self.input
    }
}

impl<'i, I> ByteLocation for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
{
    fn byte_offset(&self) -> usize {
        self.offset
    }
    fn byte_end(&self) -> usize {
        self.offset + self.input.len_utf8()
    }
    fn byte_range(&self) -> Range<usize> {
        Range {
            start: self.byte_offset(),
            end: self.byte_end(),
        }
    }
}

#[derive(Clone)]
pub struct RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    line_index: usize,
    input_line_offset: usize,
    located_span: LocatedSpan<'i, I::Slice>,
    input_start: I,
    _i: PhantomData<&'i ()>,
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn new(input: I) -> Self {
        let slice = input.slice_bytes(0..input.len_utf8());
        Self {
            line_index: Default::default(),
            located_span: LocatedSpan::inner_new(slice, 0),
            input_start: input,
            input_line_offset: 0,
            _i: PhantomData,
        }
    }

    fn inner_new(
        input_start: I,
        input: I::Slice,
        input_line_offset: usize,
        line_index: usize,
        offset: usize,
    ) -> Self {
        Self {
            line_index,
            located_span: LocatedSpan::inner_new(input, offset),
            input_start,
            input_line_offset,
            _i: PhantomData,
        }
    }

    pub fn line_index(&self) -> usize {
        self.line_index
    }

    pub fn byte_line_range(&self) -> Range<usize> {
        let offset = self.byte_offset() - self.input_line_offset;
        offset..(self.located_span.input().len_utf8() + offset)
    }

    pub fn input(&self) -> I::Slice {
        self.located_span.input()
    }
    pub fn byte_range(&self) -> Range<usize> {
        Range {
            start: self.byte_offset(),
            end: self.byte_offset() + self.located_span.input().len_utf8(),
        }
    }
}

impl<'i, I> ByteLocation for RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    fn byte_range(&self) -> Range<usize> {
        self.located_span.byte_range()
    }
    fn byte_end(&self) -> usize {
        self.located_span.byte_end()
    }
    fn byte_offset(&self) -> usize {
        self.located_span.byte_offset()
    }
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf16TextLen,
    I::Slice: Utf16TextLen + Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn utf16_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_utf16();
        Range {
            start: offset,
            end: offset + self.input().len_utf16(),
        }
    }
    pub fn utf16_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.located_span.byte_offset())
            .len_utf16();
        Range {
            start: offset,
            end: offset + self.input().len_utf16(),
        }
    }
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf32TextLen,
    I::Slice: Utf32TextLen + Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn utf32_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_utf32();
        Range {
            start: offset,
            end: offset + self.input().len_utf32(),
        }
    }
    pub fn utf32_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.byte_offset())
            .len_utf32();
        Range {
            start: offset,
            end: offset + self.input().len_utf32(),
        }
    }
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + GraphemeTextLen,
    I::Slice: GraphemeTextLen + Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn grapheme_line_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input().len_grapheme(),
        }
    }
    pub fn grapheme_range(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.byte_offset())
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input().len_grapheme(),
        }
    }
}

impl<'i, I> Deref for RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    type Target = I::Slice;
    fn deref(&self) -> &Self::Target {
        &self.located_span.input
    }
}

impl<'i, I> DerefMut for RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.located_span.input
    }
}

impl<'i, I> Copy for RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
}

impl<'i, I> Copy for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: TextInput<'i>,
{
}

impl<'i, I> TextInput<'i> for RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + 'i,
    I::Slice: SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    type Slice = RichLocatedSpan<'i, I>;
    type Chunks = <I::Slice as TextInput<'i>>::Chunks;
    fn len_bytes(self) -> usize {
        self.input().len_bytes()
    }
    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        self.input().chunks_from(byte_offset)
    }
    fn slice_by_location(self, location_context: &super::LocationContext) -> Self::Slice {
        Self::inner_new(
            self.input_start,
            self.input_start
                .slice_bytes(location_context.byte_range.clone()),
            location_context.line_byte_offset,
            location_context.line_index,
            location_context.byte_range.start,
        )
    }
}

impl<'i, I> TextInput<'i> for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + 'i,
    I::Slice: TextInput<'i>,
{
    type Slice = LocatedSpan<'i, I>;
    type Chunks = I::Chunks;

    fn slice_by_location(self, location_context: &super::LocationContext) -> Self::Slice {
        LocatedSpan::inner_new(self.input(), location_context.byte_range.start)
    }

    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        self.input.chunks_from(byte_offset)
    }
    fn len_bytes(self) -> usize {
        self.input.len_utf8()
    }
}
