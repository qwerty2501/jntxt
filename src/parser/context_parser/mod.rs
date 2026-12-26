mod general_context_parser;

use crate::parser::ParsedFragment;

pub(crate) use general_context_parser::*;
use winnow::stream::{Stream, StreamIsPartial};

pub trait ContextParser<'a, S, WD>
where
    S: StreamIsPartial + Stream,
{
    fn parse(input: &mut S) -> winnow::Result<ParsedFragment<S::Slice, &'a WD>>;
}
