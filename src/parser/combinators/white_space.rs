use winnow::{
    Parser,
    stream::{SliceLen, Stream, StreamIsPartial},
    token::take_while,
};

use crate::{
    Phrase, WhiteSpacePhrase, WhiteSpaceType,
    parser::{
        ParsedFragment,
        combinators::char::{is_space, is_tab, is_zenkaku_space},
    },
};
pub(crate) fn space<'a, S, DW>(input: &mut S) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
    S::Slice: SliceLen,
{
    take_while(1.., is_space)
        .map(|s: S::Slice| {
            let len = s.slice_len();
            ParsedFragment::new(
                s,
                Phrase::new_white_space(WhiteSpacePhrase::new(len, WhiteSpaceType::Space)),
            )
        })
        .parse_next(input)
}

pub(crate) fn zenkaku_space<'a, S, DW>(
    input: &mut S,
) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
    S::Slice: SliceLen,
{
    take_while(1.., is_zenkaku_space)
        .map(|s: S::Slice| {
            let len = s.slice_len() / '　'.len_utf8();
            ParsedFragment::new(
                s,
                Phrase::new_white_space(WhiteSpacePhrase::new(len, WhiteSpaceType::ZenkakuSpace)),
            )
        })
        .parse_next(input)
}

pub(crate) fn tab<'a, S, DW>(input: &mut S) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
    S::Slice: SliceLen,
{
    take_while(1.., is_tab)
        .map(|s: S::Slice| {
            let len = s.slice_len();
            ParsedFragment::new(
                s,
                Phrase::new_white_space(WhiteSpacePhrase::new(len, WhiteSpaceType::Tab)),
            )
        })
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use crate::dictionary::DictionaryWord;

    use super::*;
    use googletest::prelude::*;
    use rstest::*;

    #[gtest]
    #[rstest]
    #[case::space2(
        "  ",
        Ok(ParsedFragment::new(
            "  ",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Space))
        )),
        ""
    )]
    #[case::space2_after_alpha(
        "  aaa",
        Ok(ParsedFragment::new(
            "  ",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Space))
        )),
        "aaa"
    )]
    #[case::space2_after_kana(
        "  あいうえお",
        Ok(ParsedFragment::new(
            "  ",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Space))
        )),
        "あいうえお"
    )]
    #[case::zenkaku_space("　　", Err(winnow::error::ContextError::new()), "　　")]
    #[case::tab("\t\t", Err(winnow::error::ContextError::new()), "\t\t")]
    #[case::space_before_alpha("aaa  ", Err(winnow::error::ContextError::new()), "aaa  ")]
    fn space_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(space::<_, DictionaryWord>(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }

    #[gtest]
    #[rstest]
    #[case::zenkaku_space2(
        "　　",
        Ok(ParsedFragment::new(
            "　　",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::ZenkakuSpace))
        )),
        ""
    )]
    #[case::zenkaku_space2_after_alpha(
        "　　aaa",
        Ok(ParsedFragment::new(
            "　　",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::ZenkakuSpace))
        )),
        "aaa"
    )]
    #[case::zenkaku_space2_after_kana(
        "　　あいうえお",
        Ok(ParsedFragment::new(
            "　　",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::ZenkakuSpace))
        )),
        "あいうえお"
    )]
    #[case::space("  ", Err(winnow::error::ContextError::new()), "  ")]
    #[case::tab("\t\t", Err(winnow::error::ContextError::new()), "\t\t")]
    #[case::space_before_alpha("aaa  ", Err(winnow::error::ContextError::new()), "aaa  ")]
    fn zenkaku_space_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(zenkaku_space::<_, DictionaryWord>(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }

    #[gtest]
    #[rstest]
    #[case::tab2(
        "\t\t",
        Ok(ParsedFragment::new(
            "\t\t",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Tab))
        ),),
        ""
    )]
    #[case::tab2_after_alpha(
        "\t\taaa",
        Ok(ParsedFragment::new(
            "\t\t",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Tab))
        )),
        "aaa"
    )]
    #[case::tab2_after_kana(
        "\t\tあいうえお",
        Ok(ParsedFragment::new(
            "\t\t",
            Phrase::new_white_space(WhiteSpacePhrase::new(2, WhiteSpaceType::Tab))
        )),
        "あいうえお"
    )]
    #[case::zenkaku_space("　　", Err(winnow::error::ContextError::new()), "　　")]
    #[case::space("  ", Err(winnow::error::ContextError::new()), "  ")]
    #[case::space_before_alpha("aaa  ", Err(winnow::error::ContextError::new()), "aaa  ")]
    fn tab_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(tab::<_, DictionaryWord>(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }
}
