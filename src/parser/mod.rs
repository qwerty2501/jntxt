mod combinators;
mod context_parser;
pub(crate) mod general_parser;
pub(crate) mod parse_dictionary;
pub mod stream;

use crate::stream::{SliceLen, Stream, StreamIsPartial};
use derive_getters::Getters;
use derive_new::new;
use general_parser::*;
use thiserror::Error;

use crate::{
    Phrase, PreparedDictionary, dictionary::DictionaryWord,
    parser::context_parser::GeneralContextParser,
};

#[derive(new, Error, Debug)]
pub enum Error {
    #[error("辞書作成に失敗しました")]
    CreateDictionary(crawdad::errors::CrawdadError),

    #[error("辞書シリアライズに失敗しました")]
    SerializeDictionary,
}
pub type Result<T> = core::result::Result<T, Error>;

pub struct Parser<X = ()>(GeneralParser<DictionaryWord<X>>);

impl Default for Parser<()> {
    fn default() -> Self {
        Self(GeneralParser::<DictionaryWord<()>>::default())
    }
}

impl<X> TryFrom<PreparedDictionary<DictionaryWord<X>>> for Parser<X>
where
    X: Clone,
{
    type Error = Error;
    fn try_from(
        value: PreparedDictionary<DictionaryWord<X>>,
    ) -> std::result::Result<Self, Self::Error> {
        Ok(Self(GeneralParser::try_from(value)?))
    }
}

impl Parser<()> {
    pub fn try_new<X>(words: impl Into<Vec<DictionaryWord<X>>>) -> Result<Parser<X>> {
        Ok(Parser::<X>(GeneralParser::<DictionaryWord<X>>::try_new(
            words,
        )?))
    }
}

impl<X> Parser<X> {
    pub fn parse_iter<S>(
        &self,
        text: S,
    ) -> impl Iterator<Item = ParsedFragment<S::Slice, &DictionaryWord<X>>>
    where
        S: StreamIsPartial + Stream<Token = char>,
        S::Slice: SliceLen + Clone,
    {
        self.0.parse_iter::<S, GeneralContextParser>(text)
    }
}

#[derive(new, Getters, Clone, PartialEq, Debug)]
#[new(visibility = "pub(crate)")]
pub struct ParsedFragment<S, DW> {
    fragment: S,
    phrase: Phrase<S, DW>,
}

impl<S: ToOwned + ?Sized, DW: ToOwned + ?Sized> ParsedFragment<&S, &DW> {
    pub fn materialize(&self) -> ParsedFragment<S::Owned, DW::Owned> {
        self.map(|s| (*s).to_owned(), |dw| (*dw).to_owned())
    }
}

impl<S, DW> ParsedFragment<S, DW> {
    pub fn map<NS, NDW>(
        &self,
        mut map_s: impl FnMut(&S) -> NS,
        map_dw: impl FnMut(&DW) -> NDW,
    ) -> ParsedFragment<NS, NDW> {
        ParsedFragment::<NS, NDW>::new(map_s(self.fragment()), self.phrase().map(map_s, map_dw))
    }
}

#[cfg(test)]
mod tests {

    use crate::{DictionaryPhrase, NewLinePhrase, PlainPhrase, RubyPhrase, RubyType};

    use super::*;
    use googletest::prelude::*;
    use rstest::*;

    #[fixture]
    fn words() -> Vec<DictionaryWord> {
        vec![DictionaryWord::new(
            "大砲".into(),
            "たいほう".into(),
            "foo".into(),
        )]
    }

    fn phrase_case1() -> Vec<ParsedFragment<&'static str, &'static DictionaryWord>> {
        vec![
            ParsedFragment::new(
                "大砲を撃て",
                Phrase::new_plain(PlainPhrase::new("大砲を撃て")),
            ),
            ParsedFragment::new(
                "\n",
                Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf)),
            ),
            ParsedFragment::new(
                "|大砲(たいほう)",
                Phrase::new_ruby(RubyPhrase::new("大砲", "たいほう", RubyType::Instruction)),
            ),
            ParsedFragment::new(
                "\n",
                Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf)),
            ),
        ]
    }

    #[rstest]
    #[gtest]
    #[case(include_str!("test_data/parse_without_dic_works/case1.txt"), phrase_case1())]
    fn parse_without_dic_works(
        #[case] text: &str,
        #[case] expected: Vec<ParsedFragment<&str, &DictionaryWord>>,
    ) {
        let parser = Parser::default();
        assert_that!(parser.parse_iter(text).collect::<Vec<_>>(), eq(&expected));
    }

    #[gtest]
    fn parse_with_dic() -> std::result::Result<(), Error> {
        let text = include_str!("test_data/parse_with_dic/case1.txt");
        let w = DictionaryWord::new("大砲".into(), "たいほう".into(), "foo".into());
        let expected: Vec<ParsedFragment<&str, &DictionaryWord>> = vec![
            ParsedFragment::new(
                "大砲",
                Phrase::new_dictionary_word(DictionaryPhrase::new("大砲", &w)),
            ),
            ParsedFragment::new("を撃て", Phrase::new_plain(PlainPhrase::new("を撃て"))),
            ParsedFragment::new(
                "\n",
                Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf)),
            ),
            ParsedFragment::new(
                "|大砲(たいほう)",
                Phrase::new_ruby(RubyPhrase::new("大砲", "たいほう", RubyType::Instruction)),
            ),
            ParsedFragment::new(
                "\n",
                Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf)),
            ),
        ];
        let dic_words = words();
        let parser = Parser::try_new(dic_words)?;

        let actual = parser
            .parse_iter(text)
            .collect::<Vec<ParsedFragment<&str, &DictionaryWord>>>();
        assert_that!(actual, eq(&expected));
        Ok(())
    }

    #[gtest]
    fn parse_kanji_run_with_dic_and_ruby() -> std::result::Result<(), Error> {
        let word = DictionaryWord::new("字".into(), "じ".into(), "desc".into());
        let parser = Parser::try_new(vec![word.clone()])?;
        let actual = parser
            .parse_iter("漢字あ漢字《かんじ》")
            .collect::<Vec<ParsedFragment<&str, &DictionaryWord>>>();
        let expected = vec![
            ParsedFragment::new("漢", Phrase::new_plain(PlainPhrase::new("漢"))),
            ParsedFragment::new(
                "字",
                Phrase::new_dictionary_word(DictionaryPhrase::new("字", &word)),
            ),
            ParsedFragment::new("あ", Phrase::new_plain(PlainPhrase::new("あ"))),
            ParsedFragment::new(
                "漢字《かんじ》",
                Phrase::new_ruby(RubyPhrase::new("漢字", "かんじ", RubyType::KanjiWithRuby)),
            ),
        ];
        assert_that!(actual, eq(&expected));
        Ok(())
    }
}
