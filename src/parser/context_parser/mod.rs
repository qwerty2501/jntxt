mod general_context_parser;

use crate::parser::ParsedFragment;

pub(crate) use general_context_parser::*;
use winnow::stream::{Stream, StreamIsPartial};

pub trait ContextParser<'a, S, WD>
where
    S: StreamIsPartial + Stream,
{
    fn parse(input: &mut S) -> winnow::Result<ParsedFragment<S::Slice, &'a WD>>;

    #[inline]
    fn maybe_starts_with(_first: &S::Token) -> bool {
        true
    }

    #[inline]
    fn parse_with_first(
        input: &mut S,
        _first: S::Token,
    ) -> winnow::Result<ParsedFragment<S::Slice, &'a WD>> {
        Self::parse(input)
    }
}
