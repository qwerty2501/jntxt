use winnow::{
    Parser,
    error::ContextError,
    stream::{Stream, StreamIsPartial},
    token::{take_till, take_while},
};

use crate::{
    Phrase, RubyPhrase, RubyType,
    parser::{
        ParsedFragment,
        combinators::char::{
            is_end_ruby, is_ideographic_variation_sequence, is_kanji, is_new_line_escape,
            is_start_instruction, is_start_ruby,
        },
    },
};

pub(crate) fn ruby_instruction<'a, S, DW>(
    input: &mut S,
) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    match input.next_token() {
        Some(c) if is_start_instruction(c) => {}
        _ => {
            input.reset(&start);
            return Err(ContextError::new());
        }
    }
    let result = (
        take_till(1.., |c| is_start_ruby(c) || is_new_line_escape(c)),
        ruby,
    )
        .parse_next(input);
    if let Ok((target, ruby)) = result {
        let len = input.offset_from(&start);
        input.reset(&start);
        let fragment = input.next_slice(len);
        Ok(ParsedFragment::new(
            fragment,
            Phrase::new_ruby(RubyPhrase::new(target, ruby, RubyType::Instruction)),
        ))
    } else {
        input.reset(&start);
        Err(ContextError::new())
    }
}

fn ruby<S>(input: &mut S) -> winnow::Result<S::Slice>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    match input.next_token() {
        Some(c) if is_start_ruby(c) => {}
        _ => return Err(ContextError::new()),
    }
    let ruby = take_till(0.., |c| is_end_ruby(c) || is_new_line_escape(c)).parse_next(input)?;
    match input.next_token() {
        Some(c) if is_end_ruby(c) => Ok(ruby),
        _ => Err(ContextError::new()),
    }
}

#[cfg(test)]
pub(crate) fn kanji_ruby<'a, S, DW>(
    input: &mut S,
) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    kanji_ruby_or_skip(input).map_err(|_| ContextError::new())
}

pub(crate) fn kanji_ruby_or_skip<'a, S, DW>(
    input: &mut S,
) -> std::result::Result<ParsedFragment<S::Slice, &'a DW>, usize>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    if consume_kanji(input).is_err() {
        input.reset(&start);
        return Err(0);
    }
    let kanji_len = input.offset_from(&start);
    let Ok(ruby) = ruby(input) else {
        input.reset(&start);
        return Err(kanji_len);
    };
    let after = input.checkpoint();
    let total_len = input.offset_from(&start);
    input.reset(&start);
    let fragment = input.next_slice(total_len);
    input.reset(&start);
    let kanji = input.next_slice(kanji_len);
    input.reset(&after);
    Ok(ParsedFragment::new(
        fragment,
        Phrase::new_ruby(RubyPhrase::new(kanji, ruby, RubyType::KanjiWithRuby)),
    ))
}

#[inline]
fn consume_kanji<S>(input: &mut S) -> winnow::Result<()>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    match input.next_token() {
        Some(c) if is_kanji(c) => {}
        _ => return Err(ContextError::new()),
    }
    let _ = take_while(0.., |c| {
        is_kanji(c) || is_ideographic_variation_sequence(c)
    })
    .parse_next(input)?;
    Ok(())
}

#[cfg(test)]
fn kanji<S>(input: &mut S) -> winnow::Result<S::Slice>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    if consume_kanji(input).is_err() {
        input.reset(&start);
        return Err(ContextError::new());
    }
    let len = input.offset_from(&start);
    input.reset(&start);
    Ok(input.next_slice(len))
}

#[cfg(test)]
mod tests {
    use crate::dictionary::DictionaryWord;

    use super::*;
    use googletest::prelude::*;
    use rstest::*;
    use winnow::error;

    #[gtest]
    #[rstest]
    #[case(
        "|玄人(くろうと)",
        Ok(ParsedFragment::new(
            "|玄人(くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::Instruction))
        )),
        ""
    )]
    #[case(
        "|玄人《くろうと》",
        Ok(ParsedFragment::new(
            "|玄人《くろうと》",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::Instruction))
        )),
        ""
    )]
    #[case(
        "|玄人《くろうと)",
        Ok(ParsedFragment::new(
            "|玄人《くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::Instruction))
        )),
        ""
    )]
    #[case(
        "|玄人《)",
        Ok(ParsedFragment::new(
            "|玄人《)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "", RubyType::Instruction))
        )),
        ""
    )]
    #[case(
        "|玄人(くろうと)ありうど",
        Ok(ParsedFragment::new(
            "|玄人(くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::Instruction))
        )),
        "ありうど"
    )]
    #[case(
        "あいうえお|玄人(くろうと)",
        Err(error::ContextError::new()),
        "あいうえお|玄人(くろうと)"
    )]
    #[case(
        "|玄\n人(くろうと)",
        Err(error::ContextError::new()),
        "|玄\n人(くろうと)"
    )]
    #[case(
        "|玄人\n(くろうと)",
        Err(error::ContextError::new()),
        "|玄人\n(くろうと)"
    )]
    #[case(
        "|玄人(くろ\nうと)",
        Err(error::ContextError::new()),
        "|玄人(くろ\nうと)"
    )]
    fn ruby_instruction_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(ruby_instruction(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }

    #[gtest]
    #[rstest]
    #[case(
        "玄人(くろうと)",
        Ok(ParsedFragment::new(
            "玄人(くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::KanjiWithRuby))
        )),
        ""
    )]
    #[case(
        "玄人《くろうと》",
        Ok(ParsedFragment::new(
            "玄人《くろうと》",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::KanjiWithRuby))
        )),
        ""
    )]
    #[case(
        "玄人《くろうと)",
        Ok(ParsedFragment::new(
            "玄人《くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::KanjiWithRuby))
        )),
        ""
    )]
    #[case(
        "玄人《)",
        Ok(ParsedFragment::new(
            "玄人《)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "", RubyType::KanjiWithRuby))
        )),
        ""
    )]
    #[case(
        "玄人(くろうと)ありうど",
        Ok(ParsedFragment::new(
            "玄人(くろうと)",
            Phrase::new_ruby(RubyPhrase::new("玄人", "くろうと", RubyType::KanjiWithRuby))
        )),
        "ありうど"
    )]
    #[case(
        "あいうえお|玄人(くろうと)",
        Err(error::ContextError::new()),
        "あいうえお|玄人(くろうと)"
    )]
    #[case("|玄人(くろうと)", Err(error::ContextError::new()), "|玄人(くろうと)")]
    #[case(
        "|玄人\n(くろうと)",
        Err(error::ContextError::new()),
        "|玄人\n(くろうと)"
    )]
    #[case(
        "玄人(くろ\nうと)",
        Err(error::ContextError::new()),
        "玄人(くろ\nうと)"
    )]
    fn kanji_ruby_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(kanji_ruby(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }

    #[gtest]
    #[rstest]
    #[case("葛󠄀", Ok("葛󠄀"), "")]
    fn kanji_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<&str>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(kanji(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }
}
