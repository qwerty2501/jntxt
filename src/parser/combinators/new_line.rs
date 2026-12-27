use winnow::{
    error::ContextError,
    stream::{Stream, StreamIsPartial},
};

use crate::{NewLinePhrase, NewLineType, Phrase, parser::ParsedFragment};

pub(crate) fn new_line<'a, S, DW>(input: &mut S) -> winnow::Result<ParsedFragment<S::Slice, &'a DW>>
where
    S: StreamIsPartial + Stream<Token = char>,
{
    let start = input.checkpoint();
    match input.next_token() {
        Some('\n') => {
            let len = input.offset_from(&start);
            input.reset(&start);
            let fragment = input.next_slice(len);
            Ok(ParsedFragment::new(
                fragment,
                Phrase::new_new_line(NewLinePhrase::new(NewLineType::Lf)),
            ))
        }
        Some('\r') => match input.next_token() {
            Some('\n') => {
                let len = input.offset_from(&start);
                input.reset(&start);
                let fragment = input.next_slice(len);
                Ok(ParsedFragment::new(
                    fragment,
                    Phrase::new_new_line(NewLinePhrase::new(NewLineType::CrLf)),
                ))
            }
            _ => {
                input.reset(&start);
                Err(ContextError::new())
            }
        },
        _ => {
            input.reset(&start);
            Err(ContextError::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::dictionary::DictionaryWord;

    use super::*;
    use googletest::prelude::*;
    use rstest::*;

    #[gtest]
    #[rstest]
    #[case::rn(
        "\r\n",
        Ok(ParsedFragment::new(
            "\r\n",
            Phrase::new_new_line(NewLinePhrase::new(NewLineType::CrLf))
        )),
        ""
    )]
    #[case::n(
        "\n",
        Ok(ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(NewLineType::Lf)))),
        ""
    )]
    #[case::n_with_alpha(
        "\naaa",
        Ok(ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(NewLineType::Lf)))),
        "aaa"
    )]
    #[case::n_with_kana(
        "\nあいうえお",
        Ok(ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(NewLineType::Lf)))),
        "あいうえお"
    )]
    #[case::n_is_not_first("aaaa\n", Err(winnow::error::ContextError::new()), "aaaa\n")]
    fn new_line_works(
        #[case] mut input: &str,
        #[case] expected: winnow::Result<ParsedFragment<&str, &DictionaryWord>>,
        #[case] after: &str,
    ) {
        let input = &mut input;
        assert_that!(new_line::<_, DictionaryWord>(input), eq(&expected));
        assert_that!(input, eq(&&after));
    }
}
