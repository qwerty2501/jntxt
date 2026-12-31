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
        self.end
    }
    pub fn range_byte(&self) -> Range<usize> {
        self.offset_byte()..self.end_byte()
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
            located_span: LocatedSpan::inner_new(input_start, offset, offset + input.len_utf8()),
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
            .slice_bytes(self.input_line_offset..self.offset_byte())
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
            .slice_bytes(self.input_line_offset..self.offset_byte())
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
            .slice_bytes(self.input_line_offset..self.offset_byte())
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
            self.input_line_offset + location_context.line_byte_offset,
            self.line_index + location_context.line_index,
            self.offset_byte() + location_context.byte_range.start,
        )
    }
}

impl<'i, I> TextInput<'i> for LocatedSpan<'i, I>
where
    I: SliceBytesTextInput<'i> + 'i,
    I::Slice: TextInput<'i>,
{
    type Slice = LocatedSpan<'i, I>;
    type Chunks = <<I as TextInput<'i>>::Slice as TextInput<'i>>::Chunks;

    fn slice_by_location(self, location_context: &super::LocationContext) -> Self::Slice {
        LocatedSpan::inner_new(
            self.input_start,
            self.offset + location_context.byte_range.start,
            self.offset + location_context.byte_range.end,
        )
    }

    fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
        self.input().chunks_from(byte_offset)
    }
    fn len_bytes(self) -> usize {
        self.input().len_utf8()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text_input::LocationContext;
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

    #[gtest]
    #[rstest]
    #[case("", 0..0, "", 0..0, 0..0, 0..0)]
    #[case("炎炎の炎", 0..12, "炎炎の炎", 0..4, 0..4, 0..4)]
    #[case("炎炎の炎", 3..9, "炎の", 1..3, 1..3, 1..3)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 0..1, "a", 0..1, 0..1, 0..1)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 1..4, "炎", 1..2, 1..2, 1..2)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 4..8, "😀", 2..4, 2..3, 2..3)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 8..11, "e\u{0301}", 4..6, 3..5, 3..4)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 11..36, "👨‍👩‍👧‍👦", 6..17, 5..12, 4..5)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 36..43, "葛󠄀", 17..20, 12..14, 5..6)]
    #[case("a炎😀e\u{0301}👨‍👩‍👧‍👦葛󠄀", 8..8, "", 4..4, 3..3, 3..3)]
    fn located_span_slice_ranges_work(
        #[case] input: &str,
        #[case] byte_range: Range<usize>,
        #[case] expected_input: &str,
        #[case] expected_utf16: Range<usize>,
        #[case] expected_utf32: Range<usize>,
        #[case] expected_grapheme: Range<usize>,
    ) {
        let span = LocatedSpan::new(input);
        let sliced = span.slice_by_location(&LocationContext::new(byte_range.clone(), 0, 0));

        assert_that!(sliced.input(), eq(expected_input));
        assert_that!(sliced.offset_byte(), eq(byte_range.start));
        assert_that!(sliced.end_byte(), eq(byte_range.end));
        assert_that!(sliced.range_byte(), eq(&byte_range));
        assert_that!(sliced.range_utf16(), eq(&expected_utf16));
        assert_that!(sliced.range_utf32(), eq(&expected_utf32));
        assert_that!(sliced.range_grapheme(), eq(&expected_grapheme));
    }

    #[gtest]
    #[rstest]
    #[case("炎炎の炎", 0..12, 12, 0, vec!["炎炎の炎"])]
    #[case("炎炎の炎", 0..12, 12, 3, vec!["炎の炎"])]
    #[case("炎炎の炎", 3..9, 6, 0, vec!["炎の"])]
    #[case("炎炎の炎", 3..9, 6, 3, vec!["の"])]
    #[case("", 0..0, 0, 0, vec![""])]
    fn located_span_text_input_works(
        #[case] input: &str,
        #[case] byte_range: Range<usize>,
        #[case] expected_len: usize,
        #[case] chunk_offset: usize,
        #[case] expected_chunks: Vec<&str>,
    ) {
        let span =
            LocatedSpan::new(input).slice_by_location(&LocationContext::new(byte_range, 0, 0));

        assert_that!(span.len_bytes(), eq(expected_len));
        let chunks: Vec<&str> = span.chunks_from(chunk_offset).collect();
        assert_that!(chunks, eq(&expected_chunks));
    }

    #[gtest]
    fn located_span_nested_slice_by_location_works() {
        let span = LocatedSpan::new("abcdef");
        let first = span.slice_by_location(&LocationContext::new(1..5, 0, 0));
        let second = first.slice_by_location(&LocationContext::new(1..3, 0, 0));

        assert_that!(first.input(), eq("bcde"));
        assert_that!(second.input(), eq("cd"));
        assert_that!(second.offset_byte(), eq(2));
        assert_that!(second.end_byte(), eq(4));
        assert_that!(second.range_byte(), eq(&(2..4)));
    }

    #[gtest]
    #[rstest]
    #[case("", 0, 0..0, 0..0, 0..0, 0..0, 0..0, 0..0, 0..0, 0..0)]
    #[case("炎炎の炎", 0, 0..12, 0..12, 0..4, 0..4, 0..4, 0..4, 0..4, 0..4)]
    fn new_rich_located_span_works(
        #[case] input: &str,
        #[case] expected_line_index: usize,
        #[case] expected_byte: Range<usize>,
        #[case] expected_line_byte: Range<usize>,
        #[case] expected_utf16: Range<usize>,
        #[case] expected_line_utf16: Range<usize>,
        #[case] expected_utf32: Range<usize>,
        #[case] expected_line_utf32: Range<usize>,
        #[case] expected_grapheme: Range<usize>,
        #[case] expected_line_grapheme: Range<usize>,
    ) {
        let actual = RichLocatedSpan::new(input);

        assert_that!(actual.input(), eq(input));
        assert_that!(actual.line_index(), eq(expected_line_index));
        assert_that!(actual.offset_byte(), eq(expected_byte.start));
        assert_that!(actual.end_byte(), eq(expected_byte.end));
        assert_that!(actual.range_byte(), eq(&expected_byte));
        assert_that!(actual.range_line_byte(), eq(&expected_line_byte));
        assert_that!(actual.range_utf16(), eq(&expected_utf16));
        assert_that!(actual.range_line_utf16(), eq(&expected_line_utf16));
        assert_that!(actual.range_utf32(), eq(&expected_utf32));
        assert_that!(actual.range_line_utf32(), eq(&expected_line_utf32));
        assert_that!(actual.range_grapheme(), eq(&expected_grapheme));
        assert_that!(actual.range_line_grapheme(), eq(&expected_line_grapheme));
    }

    #[gtest]
    #[rstest]
    // "炎😀\n" (bytes 0..8, utf16 0..4, utf32 0..3, grapheme 0..3)
    // "e\u{0301}あいう\n" (bytes 8..21, utf16 4..10, utf32 3..9, grapheme 3..8)
    // "葛󠄀の" (bytes 21..31, utf16 10..14, utf32 9..12, grapheme 8..10)
    #[case::line0_start(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        0..3, 0, 0,
        "炎",
        0..3, 0..1, 0..1, 0..1, 0..1, 0..1, 0..1
    )]
    #[case::line0_after_kanji(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        3..7, 0, 0,
        "😀",
        3..7, 1..3, 1..3, 1..2, 1..2, 1..2, 1..2
    )]
    #[case::line1_start(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        8..11, 1, 8,
        "e\u{0301}",
        0..3, 4..6, 0..2, 3..5, 0..2, 3..4, 0..1
    )]
    #[case::line1_middle(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        11..17, 1, 8,
        "あい",
        3..9, 6..8, 2..4, 5..7, 2..4, 4..6, 1..3
    )]
    #[case::line1_empty(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        14..14, 1, 8,
        "",
        6..6, 7..7, 3..3, 6..6, 3..3, 5..5, 2..2
    )]
    #[case::line2_after_ivs(
        "炎😀\ne\u{0301}あいう\n葛󠄀の",
        28..31, 2, 21,
        "の",
        7..10, 13..14, 3..4, 11..12, 2..3, 9..10, 1..2
    )]
    fn rich_located_span_slice_ranges_work(
        #[case] input: &str,
        #[case] byte_range: Range<usize>,
        #[case] line_index: usize,
        #[case] line_byte_offset: usize,
        #[case] expected_input: &str,
        #[case] expected_line_byte: Range<usize>,
        #[case] expected_utf16: Range<usize>,
        #[case] expected_line_utf16: Range<usize>,
        #[case] expected_utf32: Range<usize>,
        #[case] expected_line_utf32: Range<usize>,
        #[case] expected_grapheme: Range<usize>,
        #[case] expected_line_grapheme: Range<usize>,
    ) {
        let span = RichLocatedSpan::new(input);
        let sliced = span.slice_by_location(&LocationContext::new(
            byte_range.clone(),
            line_index,
            line_byte_offset,
        ));

        assert_that!(sliced.input(), eq(expected_input));
        assert_that!(sliced.line_index(), eq(line_index));
        assert_that!(sliced.offset_byte(), eq(byte_range.start));
        assert_that!(sliced.end_byte(), eq(byte_range.end));
        assert_that!(sliced.range_byte(), eq(&byte_range));
        assert_that!(sliced.range_line_byte(), eq(&expected_line_byte));
        assert_that!(sliced.range_utf16(), eq(&expected_utf16));
        assert_that!(sliced.range_line_utf16(), eq(&expected_line_utf16));
        assert_that!(sliced.range_utf32(), eq(&expected_utf32));
        assert_that!(sliced.range_line_utf32(), eq(&expected_line_utf32));
        assert_that!(sliced.range_grapheme(), eq(&expected_grapheme));
        assert_that!(sliced.range_line_grapheme(), eq(&expected_line_grapheme));
    }

    #[gtest]
    #[rstest]
    #[case("炎炎の炎", 0..12, 0, 0, 12, 0, vec!["炎炎の炎"])]
    #[case("炎炎の炎", 0..12, 0, 0, 12, 3, vec!["炎の炎"])]
    #[case("炎炎の炎", 3..9, 0, 0, 6, 0, vec!["炎の"])]
    #[case("炎炎の炎", 3..9, 0, 0, 6, 3, vec!["の"])]
    #[case("a\nbc", 2..4, 1, 2, 2, 0, vec!["bc"])]
    #[case("", 0..0, 0, 0, 0, 0, vec![""])]
    fn rich_located_span_text_input_works(
        #[case] input: &str,
        #[case] byte_range: Range<usize>,
        #[case] line_index: usize,
        #[case] line_byte_offset: usize,
        #[case] expected_len: usize,
        #[case] chunk_offset: usize,
        #[case] expected_chunks: Vec<&str>,
    ) {
        let span = RichLocatedSpan::new(input).slice_by_location(&LocationContext::new(
            byte_range,
            line_index,
            line_byte_offset,
        ));

        assert_that!(span.len_bytes(), eq(expected_len));
        let chunks: Vec<&str> = span.chunks_from(chunk_offset).collect();
        assert_that!(chunks, eq(&expected_chunks));
    }

    #[gtest]
    fn rich_located_span_nested_slice_by_location_works() {
        let span = RichLocatedSpan::new("ab\ncdef\ngh");
        let first = span.slice_by_location(&LocationContext::new(3..7, 1, 3));
        let second = first.slice_by_location(&LocationContext::new(1..3, 0, 0));

        assert_that!(first.input(), eq("cdef"));
        assert_that!(second.input(), eq("de"));
        assert_that!(second.line_index(), eq(1));
        assert_that!(second.offset_byte(), eq(4));
        assert_that!(second.end_byte(), eq(6));
        assert_that!(second.range_byte(), eq(&(4..6)));
        assert_that!(second.range_line_byte(), eq(&(1..3)));
    }
}
