use std::{marker::PhantomData, ops::Range};

use crate::{
    TextInput,
    text_input::{GraphemeTextLen, SliceBytesTextInput, Utf8TextLen, Utf16TextLen, Utf32TextLen},
};

#[derive(Clone, PartialEq, Debug)]
pub struct LocatedSpan<'i, I> {
    offset: usize,
    end: usize,
    input_start: I,
    _i: PhantomData<&'i ()>,
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: TextInput<'i>,
{
    #[inline]
    pub fn new(input: I) -> Self {
        Self::inner_new(input, 0, input.len_utf8())
    }

    #[inline]
    fn inner_new(input_start: I, offset: usize, end: usize) -> Self {
        Self {
            input_start,
            offset,
            end,
            _i: PhantomData,
        }
    }

    pub fn input(&self) -> I::Slice {
        self.input_start.slice_bytes(self.offset..self.end)
    }
    pub fn offset_byte(&self) -> usize {
        self.offset
    }
    pub fn end_byte(&self) -> usize {
        self.offset + self.input_start.len_utf8()
    }
    pub fn range_byte(&self) -> Range<usize> {
        Range {
            start: self.offset_byte(),
            end: self.end_byte(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf16TextLen,
    I::Slice: Utf16TextLen + Utf8TextLen + SliceBytesTextInput<'i>,
{
    pub fn range_utf16(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.offset_byte())
            .len_utf16();
        Range {
            start: offset,
            end: offset + self.input().len_utf16(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf32TextLen,
    I::Slice: Utf32TextLen + Utf8TextLen + SliceBytesTextInput<'i>,
{
    pub fn range_utf32(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.offset_byte())
            .len_utf32();
        Range {
            start: offset,
            end: offset + self.input().len_utf32(),
        }
    }
}

impl<'i, I> LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + GraphemeTextLen,
    I::Slice: GraphemeTextLen + Utf8TextLen + SliceBytesTextInput<'i>,
{
    pub fn range_grapheme(&self) -> Range<usize> {
        let offset = self
            .input_start
            .slice_bytes(0..self.offset_byte())
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input().len_grapheme(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    line_index: usize,
    input_line_offset: usize,
    located_span: LocatedSpan<'i, I>,
    _i: PhantomData<&'i ()>,
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i>,
    I::Slice: Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn new(input: I) -> Self {
        Self::inner_new(input, input.slice_bytes(0..input.len_utf8()), 0, 0, 0)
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
            input_line_offset,
            located_span: LocatedSpan::inner_new(input_start, offset, input.len_utf8()),
            _i: PhantomData,
        }
    }

    pub fn line_index(&self) -> usize {
        self.line_index
    }

    pub fn range_line_byte(&self) -> Range<usize> {
        let offset = self.offset_byte() - self.input_line_offset;
        offset..(self.located_span.input().len_utf8() + offset)
    }

    pub fn input(&self) -> I::Slice {
        self.located_span.input()
    }
    pub fn range_byte(&self) -> Range<usize> {
        Range {
            start: self.offset_byte(),
            end: self.offset_byte() + self.located_span.input().len_utf8(),
        }
    }
    pub fn end_byte(&self) -> usize {
        self.located_span.end_byte()
    }
    pub fn offset_byte(&self) -> usize {
        self.located_span.offset_byte()
    }
}

impl<'i, I> RichLocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + Utf16TextLen,
    I::Slice: Utf16TextLen + Utf8TextLen + SliceBytesTextInput<'i>,
    <<I as TextInput<'i>>::Slice as TextInput<'i>>::Slice: TextInput<'i>,
{
    pub fn range_line_utf16(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_utf16();
        Range {
            start: offset,
            end: offset + self.input().len_utf16(),
        }
    }
    pub fn range_utf16(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.located_span.offset_byte())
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
    pub fn range_line_utf32(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_utf32();
        Range {
            start: offset,
            end: offset + self.input().len_utf32(),
        }
    }
    pub fn range_utf32(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.offset_byte())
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
    pub fn range_line_grapheme(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.input_line_offset)
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input().len_grapheme(),
        }
    }
    pub fn range_grapheme(&self) -> Range<usize> {
        let offset = self
            .located_span
            .input_start
            .slice_bytes(0..self.offset_byte())
            .len_grapheme();
        Range {
            start: offset,
            end: offset + self.input().len_grapheme(),
        }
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
            self.located_span.input_start,
            self.located_span
                .input_start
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
        LocatedSpan::inner_new(
            self.input_start,
            location_context.byte_range.start,
            location_context.byte_range.end,
        )
    }

    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        self.input_start.chunks_from(byte_offset)
    }
    fn len_bytes(self) -> usize {
        self.input_start.len_utf8()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use rstest::*;

    #[gtest]
    #[rstest]
    #[case("炎炎の炎",LocatedSpan::<'i,&str>{
        input_start:"炎炎の炎",
        offset:0,
        end:"炎炎の炎".len(),
        _i: PhantomData,
    })]
    fn new_located_span_works<'i>(#[case] input: &str, #[case] expected: LocatedSpan<'i, &'i str>) {
        let actual = LocatedSpan::new(input);
        assert_that!(actual, eq(expected));
        assert_that!(actual.input(), eq(expected.input_start));
        assert_that!(actual.range_byte(), eq(&(expected.offset..expected.end)));
        assert_that!(actual.offset_byte(), eq(expected.offset));
        assert_that!(actual.end_byte(), eq(expected.end));
    }
}
