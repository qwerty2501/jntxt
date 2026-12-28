use winnow::error::ContextError;
use winnow::stream::{Stream, StreamIsPartial};

use crate::parser::{
    combinators::{is_kanji, is_start_instruction, kanji_ruby_or_skip, ruby_instruction},
    context_parser::ContextParser,
};

pub struct GeneralContextParser;

impl<'a, S, WD> ContextParser<'a, S, WD> for GeneralContextParser
where
    S: StreamIsPartial + Stream<Token = char>,
{
    #[inline]
    fn parse(input: &mut S) -> winnow::Result<crate::parser::ParsedFragment<S::Slice, &'a WD>> {
        match input.peek_token() {
            Some(first) => Self::parse_with_first(input, first),
            None => Err(ContextError::new()),
        }
    }

    #[inline]
    fn maybe_starts_with(first: &char) -> bool {
        is_start_instruction(*first) || is_kanji(*first)
    }

    #[inline]
    fn parse_with_first(
        input: &mut S,
        first: char,
    ) -> winnow::Result<crate::parser::ParsedFragment<S::Slice, &'a WD>> {
        Self::parse_with_first_or_skip(input, first).map_err(|_| ContextError::new())
    }

    #[inline]
    fn parse_with_first_or_skip(
        input: &mut S,
        first: char,
    ) -> std::result::Result<crate::parser::ParsedFragment<S::Slice, &'a WD>, usize> {
        if is_start_instruction(first) {
            ruby_instruction(input).map_err(|_| 0)
        } else if is_kanji(first) {
            kanji_ruby_or_skip(input)
        } else {
            Err(0)
        }
    }
}
