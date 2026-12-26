use winnow::{
    Parser,
    combinator::{delimited, preceded},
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
    let result = (
        preceded(
            take_while(1..=1, is_start_instruction),
            take_till(1.., |c| is_start_ruby(c) || is_new_line_escape(c)),
        ),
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
    let ruby = delimited(
        take_while(1..=1, is_start_ruby),
        take_till(0.., |c| is_end_ruby(c) || is_new_line_escape(c)),
        take_while(1..=1, is_end_ruby),
    )
    .parse_next(input)?;
    Ok(ruby)
}

pub(crate) fn kanji_ruby<'a, S, DW>(
    input: &mut S,
) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    let result = (kanji, ruby).parse_next(input);
    if let Ok((kanji, ruby)) = result {
        let len = input.offset_from(&start);
        input.reset(&start);
        let fragment = input.next_slice(len);
        Ok(ParsedFragment::new(
            fragment,
            Phrase::new_ruby(RubyPhrase::new(kanji, ruby, RubyType::KanjiWithRuby)),
        ))
    } else {
        input.reset(&start);
        Err(ContextError::new())
    }
}

fn kanji<S>(input: &mut S) -> winnow::Result<S::Slice>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    (
        take_while(1..=1, is_kanji),
        take_while(0.., |c| is_kanji(c) || is_ideographic_variation_sequence(c)),
    )
        .parse_next(input)?;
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
