use winnow::Parser;
use winnow::combinator::alt;
use winnow::stream::{Stream, StreamIsPartial};

use crate::parser::{
    combinators::{kanji_ruby, ruby_instruction},
    context_parser::ContextParser,
};

pub struct GeneralContextParser;

impl<'a, S, WD> ContextParser<'a, S, WD> for GeneralContextParser
where
    S: StreamIsPartial + Stream<Token = char>,
{
    #[inline]
    fn parse(input: &mut S) -> winnow::Result<crate::parser::ParsedFragment<S::Slice, &'a WD>> {
        alt((ruby_instruction, kanji_ruby)).parse_next(input)
    }
}
