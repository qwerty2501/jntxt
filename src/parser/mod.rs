mod combinators;
mod context_parser;
pub(crate) mod general_parser;
pub(crate) mod parse_dictionary;
pub mod text_input;

use derive_getters::Getters;
use derive_new::new;
use general_parser::*;
use thiserror::Error;

use crate::{
    DictionaryPhrase, Phrase, PlainPhrase, PreparedDictionary, RubyPhrase,
    dictionary::DictionaryWord, parser::context_parser::GeneralContextParser,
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

impl<X> TryFrom<PreparedDictionary<DictionaryWord<X>>> for Parser<X> {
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

pub use text_input::TextInput;

impl<X> Parser<X> {
    pub fn parse_iter<'a, T>(
        &'a self,
        text: T,
    ) -> impl Iterator<Item = ParsedFragment<T::Slice, &'a DictionaryWord<X>>>
    where
        T: TextInput<'a>,
    {
        self.0
            .parse_iter::<T, GeneralContextParser>(text)
            .map(move |frag| frag.materialize_slices(text))
    }
}

#[derive(new, Getters, Clone, PartialEq, Debug)]
#[new(visibility = "pub(crate)")]
pub struct ParsedFragment<S, DW> {
    fragment: S,
    phrase: Phrase<S, DW>,
}

impl<DW: Copy> ParsedFragment<text_input::LocationContext, DW> {
    #[inline]
    fn materialize_slices<'a, T: TextInput<'a>>(self, text: T) -> ParsedFragment<T::Slice, DW> {
        let phrase = match self.phrase {
            Phrase::Plain(plain) => {
                let s = text.slice_by_location(plain.target());
                return ParsedFragment::new(s.clone(), Phrase::new_plain(PlainPhrase::new(s)));
            }
            Phrase::DictionaryWord(dw) => {
                let s = text.slice_by_location(dw.target());
                return ParsedFragment::new(
                    s.clone(),
                    Phrase::new_dictionary_word(DictionaryPhrase::new(s, *dw.word())),
                );
            }
            Phrase::Ruby(ruby) => Phrase::new_ruby(RubyPhrase::new(
                text.slice_by_location(ruby.target()),
                text.slice_by_location(ruby.ruby()),
                *ruby.ruby_type(),
            )),
            Phrase::NewLine(nl) => Phrase::new_new_line(nl),
            Phrase::WhiteSpace(ws) => Phrase::new_white_space(ws),
        };
        ParsedFragment::new(text.slice_by_location(&self.fragment), phrase)
    }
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

    use crate::{
        DictionaryPhrase, NewLinePhrase, PlainPhrase, RubyPhrase, RubyType,
        text_input::{LocatedSpan, LocationContext, RichLocatedSpan, SliceBytesTextInput},
    };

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

    #[derive(Clone, Copy)]
    struct ChunkedStr<'a> {
        chunks: &'a [&'a str],
    }

    struct ChunkedIter<'a> {
        chunks: &'a [&'a str],
        first_slice: Option<&'a str>,
        idx: usize,
    }

    impl<'a> Iterator for ChunkedIter<'a> {
        type Item = &'a str;
        fn next(&mut self) -> Option<Self::Item> {
            if let Some(s) = self.first_slice.take() {
                return Some(s);
            }
            let item = self.chunks.get(self.idx).copied()?;
            self.idx += 1;
            Some(item)
        }
    }

    impl<'a> TextInput<'a> for ChunkedStr<'a> {
        type Slice = String;
        type Chunks = ChunkedIter<'a>;

        fn len_bytes(self) -> usize {
            self.chunks.iter().map(|c| c.len()).sum()
        }

        fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
            let mut pos = 0;
            for (i, chunk) in self.chunks.iter().enumerate() {
                let end = pos + chunk.len();
                if byte_offset < end {
                    return ChunkedIter {
                        chunks: self.chunks,
                        first_slice: Some(&chunk[byte_offset - pos..]),
                        idx: i + 1,
                    };
                }
                pos = end;
            }
            ChunkedIter {
                chunks: self.chunks,
                first_slice: None,
                idx: self.chunks.len(),
            }
        }

        fn slice_by_location(self, location_context: &LocationContext) -> Self::Slice {
            self.slice_bytes(location_context.byte_range().clone())
        }
    }

    impl<'a> SliceBytesTextInput<'a> for ChunkedStr<'a> {
        fn slice_bytes(self, range: std::ops::Range<usize>) -> Self::Slice {
            let mut out = String::new();
            let mut pos = 0;
            for chunk in self.chunks {
                let end = pos + chunk.len();
                let s = range.start.max(pos);
                let e = range.end.min(end);
                if s < e {
                    out.push_str(&chunk[s - pos..e - pos]);
                }
                pos = end;
            }
            out
        }
    }

    #[gtest]
    fn parse_chunked_rope_like_input_across_boundaries() -> std::result::Result<(), Error> {
        let word = DictionaryWord::new("大砲".into(), "たいほう".into(), "foo".into());
        let parser = Parser::try_new(vec![word.clone()])?;
        let chunks = &[
            "大",
            "",
            "砲を",
            "漢字",
            "あ",
            "漢",
            "字《かん",
            "じ》\r",
            "\n|大",
            "砲(たい",
            "ほう)  ",
            " \u{3000}",
            "\u{3000}",
        ];
        let input = ChunkedStr { chunks };
        let joined: String = chunks.iter().copied().collect();

        let chunked_actual: Vec<_> = parser
            .parse_iter(input)
            .map(|f| (f.fragment().clone(), f.phrase().to_string()))
            .collect();
        let str_expected: Vec<_> = parser
            .parse_iter(joined.as_str())
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        assert_that!(chunked_actual, eq(&str_expected));
        Ok(())
    }

    #[derive(Clone, Copy)]
    struct RopeSliceInput<'a>(ropey::RopeSlice<'a>);

    struct RopeChunks<'a> {
        first_slice: Option<&'a str>,
        chunks: Option<ropey::iter::Chunks<'a>>,
    }

    impl<'a> Iterator for RopeChunks<'a> {
        type Item = &'a str;

        fn next(&mut self) -> Option<Self::Item> {
            if let Some(s) = self.first_slice.take() {
                return Some(s);
            }
            self.chunks.as_mut()?.next()
        }
    }

    impl<'a> TextInput<'a> for RopeSliceInput<'a> {
        type Slice = ropey::RopeSlice<'a>;
        type Chunks = RopeChunks<'a>;

        fn len_bytes(self) -> usize {
            self.0.len_bytes()
        }

        fn chunks_from(self, byte_offset: usize) -> Self::Chunks {
            if byte_offset >= self.0.len_bytes() {
                return RopeChunks {
                    first_slice: None,
                    chunks: None,
                };
            }
            let (mut chunks, chunk_byte_idx, _, _) = self.0.chunks_at_byte(byte_offset);
            let first_slice = chunks.next().map(|c| &c[byte_offset - chunk_byte_idx..]);
            RopeChunks {
                first_slice,
                chunks: Some(chunks),
            }
        }

        fn slice_by_location(self, location_context: &LocationContext) -> Self::Slice {
            self.slice_bytes(location_context.byte_range().clone())
        }
    }

    impl<'a> SliceBytesTextInput<'a> for RopeSliceInput<'a> {
        fn slice_bytes(self, range: std::ops::Range<usize>) -> Self::Slice {
            self.0.byte_slice(range)
        }
    }

    #[gtest]
    fn parse_ropey_matches_str() -> std::result::Result<(), Error> {
        let kokoro = include_str!("../../benches/test_data/kokoro_utf8.txt");
        let dic_words = vec![
            DictionaryWord::new("先生".into(), "せんせい".into(), "師".into()),
            DictionaryWord::new("茶屋".into(), "ちゃや".into(), "茶店".into()),
            DictionaryWord::new("自分".into(), "じぶん".into(), "自ら".into()),
            DictionaryWord::new("好奇心".into(), "こうきしん".into(), "興味".into()),
            DictionaryWord::new("旅館".into(), "りょかん".into(), "宿".into()),
            DictionaryWord::new("避暑地".into(), "ひしょち".into(), "避暑".into()),
            DictionaryWord::new("留守".into(), "るす".into(), "不在".into()),
            DictionaryWord::new("どうして".into(), "どうして".into(), "なぜ".into()),
        ];
        let parser = Parser::try_new(dic_words)?;
        let rope = ropey::Rope::from_str(kokoro);
        assert_that!(rope.chunks().count(), gt(1));

        let rope_actual: Vec<_> = parser
            .parse_iter(RopeSliceInput(rope.slice(..)))
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();
        let str_expected: Vec<_> = parser
            .parse_iter(kokoro)
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        assert_that!(rope_actual, eq(&str_expected));
        Ok(())
    }

    fn corner_dic_words() -> &'static [DictionaryWord] {
        static WORDS: std::sync::OnceLock<Vec<DictionaryWord>> = std::sync::OnceLock::new();
        WORDS.get_or_init(|| {
            vec![
                DictionaryWord::new("大砲".into(), "たいほう".into(), "d".into()),
                DictionaryWord::new("炎".into(), "ほのお".into(), "d".into()),
                DictionaryWord::new("炎炎".into(), "えんえん".into(), "d".into()),
                DictionaryWord::new("炎炎炎".into(), "えんえんえん".into(), "d".into()),
                DictionaryWord::new("字あ".into(), "じあ".into(), "d".into()),
                DictionaryWord::new("城".into(), "しろ".into(), "d".into()),
                DictionaryWord::new("｜注".into(), "ちゅう".into(), "d".into()),
                DictionaryWord::new("\rb".into(), "あーるびー".into(), "d".into()),
            ]
        })
    }

    #[gtest]
    #[rstest]
    #[case::empty("", vec![])]
    #[case::plain_only("あいうえお", vec![
        ParsedFragment::new("あいうえお", Phrase::new_plain(PlainPhrase::new("あいうえお"))),
    ])]
    #[case::lone_cr("a\rc", vec![
        ParsedFragment::new("a\rc", Phrase::new_plain(PlainPhrase::new("a\rc"))),
    ])]
    #[case::cr_before_crlf("\r\r\n", vec![
        ParsedFragment::new("\r", Phrase::new_plain(PlainPhrase::new("\r"))),
        ParsedFragment::new("\r\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::CrLf))),
    ])]
    #[case::mixed_newlines("\n\r\n\n", vec![
        ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf))),
        ParsedFragment::new("\r\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::CrLf))),
        ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf))),
    ])]
    #[case::mixed_spaces(" \t\u{3000} ", vec![
        ParsedFragment::new(" ", Phrase::new_white_space(crate::WhiteSpacePhrase::new(1, crate::WhiteSpaceType::Space))),
        ParsedFragment::new("\t", Phrase::new_white_space(crate::WhiteSpacePhrase::new(1, crate::WhiteSpaceType::Tab))),
        ParsedFragment::new("\u{3000}", Phrase::new_white_space(crate::WhiteSpacePhrase::new(1, crate::WhiteSpaceType::ZenkakuSpace))),
        ParsedFragment::new(" ", Phrase::new_white_space(crate::WhiteSpacePhrase::new(1, crate::WhiteSpaceType::Space))),
    ])]
    #[case::empty_kanji_ruby("漢字《》", vec![
        ParsedFragment::new("漢字《》", Phrase::new_ruby(RubyPhrase::new("漢字", "", RubyType::KanjiWithRuby))),
    ])]
    #[case::ivs_kanji_ruby("葛\u{E0100}《かつ》", vec![
        ParsedFragment::new("葛\u{E0100}《かつ》", Phrase::new_ruby(RubyPhrase::new("葛\u{E0100}", "かつ", RubyType::KanjiWithRuby))),
    ])]
    #[case::instruction_all_fullwidth("｜大砲⟪たいほう⟫", vec![
        ParsedFragment::new("｜大砲⟪たいほう⟫", Phrase::new_ruby(RubyPhrase::new("大砲", "たいほう", RubyType::Instruction))),
    ])]
    #[case::unclosed_instruction_at_eof("|あ《い", vec![
        ParsedFragment::new("|あ《い", Phrase::new_plain(PlainPhrase::new("|あ《い"))),
    ])]
    #[case::unclosed_kanji_ruby_at_eof("漢字《かんじ", vec![
        ParsedFragment::new("漢字《かんじ", Phrase::new_plain(PlainPhrase::new("漢字《かんじ"))),
    ])]
    #[case::newline_breaks_kanji_ruby("漢字《か\nんじ》", vec![
        ParsedFragment::new("漢字《か", Phrase::new_plain(PlainPhrase::new("漢字《か"))),
        ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf))),
        ParsedFragment::new("んじ》", Phrase::new_plain(PlainPhrase::new("んじ》"))),
    ])]
    #[case::instruction_captures_until_first_end_ruby("|あ《い漢字《かんじ》", vec![
        ParsedFragment::new("|あ《い漢字《かんじ》", Phrase::new_ruby(RubyPhrase::new("あ", "い漢字《かんじ", RubyType::Instruction))),
    ])]
    #[case::newline_breaks_instruction("|漢\n字《かんじ》", vec![
        ParsedFragment::new("|漢", Phrase::new_plain(PlainPhrase::new("|漢"))),
        ParsedFragment::new("\n", Phrase::new_new_line(NewLinePhrase::new(crate::NewLineType::Lf))),
        ParsedFragment::new("字《かんじ》", Phrase::new_ruby(RubyPhrase::new("字", "かんじ", RubyType::KanjiWithRuby))),
    ])]
    #[case::lone_pipe("|", vec![
        ParsedFragment::new("|", Phrase::new_plain(PlainPhrase::new("|"))),
    ])]
    #[case::kanji_ruby_captures_until_first_end_ruby("漢字《かんじ|あ(い)", vec![
        ParsedFragment::new("漢字《かんじ|あ(い)", Phrase::new_ruby(RubyPhrase::new("漢字", "かんじ|あ(い", RubyType::KanjiWithRuby))),
    ])]
    #[case::kanji_ruby_priority_over_dic("大砲《たいほう》", vec![
        ParsedFragment::new("大砲《たいほう》", Phrase::new_ruby(RubyPhrase::new("大砲", "たいほう", RubyType::KanjiWithRuby))),
    ])]
    #[case::instruction_ruby_priority_over_dic("|大砲(たいほう)", vec![
        ParsedFragment::new("|大砲(たいほう)", Phrase::new_ruby(RubyPhrase::new("大砲", "たいほう", RubyType::Instruction))),
    ])]
    #[case::dic_longest_match("炎炎炎の炎炎の炎", vec![
        ParsedFragment::new("炎炎炎", Phrase::new_dictionary_word(DictionaryPhrase::new("炎炎炎", &corner_dic_words()[3]))),
        ParsedFragment::new("の", Phrase::new_plain(PlainPhrase::new("の"))),
        ParsedFragment::new("炎炎", Phrase::new_dictionary_word(DictionaryPhrase::new("炎炎", &corner_dic_words()[2]))),
        ParsedFragment::new("の", Phrase::new_plain(PlainPhrase::new("の"))),
        ParsedFragment::new("炎", Phrase::new_dictionary_word(DictionaryPhrase::new("炎", &corner_dic_words()[1]))),
    ])]
    #[case::dic_at_eof_after_plain("あいう大砲", vec![
        ParsedFragment::new("あいう", Phrase::new_plain(PlainPhrase::new("あいう"))),
        ParsedFragment::new("大砲", Phrase::new_dictionary_word(DictionaryPhrase::new("大砲", &corner_dic_words()[0]))),
    ])]
    #[case::dic_match_crossing_kanji_run_end("漢字あ城《しろ》", vec![
        ParsedFragment::new("漢", Phrase::new_plain(PlainPhrase::new("漢"))),
        ParsedFragment::new("字あ", Phrase::new_dictionary_word(DictionaryPhrase::new("字あ", &corner_dic_words()[4]))),
        ParsedFragment::new("城《しろ》", Phrase::new_ruby(RubyPhrase::new("城", "しろ", RubyType::KanjiWithRuby))),
    ])]
    #[case::dic_after_ivs_in_kanji_run("葛\u{E0100}城あ", vec![
        ParsedFragment::new("葛\u{E0100}", Phrase::new_plain(PlainPhrase::new("葛\u{E0100}"))),
        ParsedFragment::new("城", Phrase::new_dictionary_word(DictionaryPhrase::new("城", &corner_dic_words()[5]))),
        ParsedFragment::new("あ", Phrase::new_plain(PlainPhrase::new("あ"))),
    ])]
    #[case::dic_starts_with_fullwidth_pipe("｜注あ", vec![
        ParsedFragment::new("｜注", Phrase::new_dictionary_word(DictionaryPhrase::new("｜注", &corner_dic_words()[6]))),
        ParsedFragment::new("あ", Phrase::new_plain(PlainPhrase::new("あ"))),
    ])]
    #[case::dic_starts_with_lone_cr("a\rb", vec![
        ParsedFragment::new("a", Phrase::new_plain(PlainPhrase::new("a"))),
        ParsedFragment::new("\rb", Phrase::new_dictionary_word(DictionaryPhrase::new("\rb", &corner_dic_words()[7]))),
    ])]
    fn parse_corner_cases(
        #[case] input: &str,
        #[case] expected: Vec<ParsedFragment<&str, &DictionaryWord>>,
    ) -> std::result::Result<(), Error> {
        let parser = Parser::try_new(corner_dic_words().to_vec())?;
        let actual: Vec<ParsedFragment<&str, &DictionaryWord>> = parser.parse_iter(input).collect();
        assert_that!(actual, eq(&expected));
        Ok(())
    }

    #[gtest]
    fn parse_empty_chunked_inputs() -> std::result::Result<(), Error> {
        let parser = Parser::try_new(vec![DictionaryWord::new(
            "大砲".into(),
            "たいほう".into(),
            "d".into(),
        )])?;
        assert_that!(parser.parse_iter(ChunkedStr { chunks: &[] }).count(), eq(0));
        assert_that!(
            parser
                .parse_iter(ChunkedStr {
                    chunks: &["", "", ""]
                })
                .count(),
            eq(0)
        );
        Ok(())
    }

    #[gtest]
    fn parse_single_char_chunks_matches_str_with_backtracking() -> std::result::Result<(), Error> {
        let dic_words = vec![
            DictionaryWord::new("大砲".into(), "たいほう".into(), "d".into()),
            DictionaryWord::new("字列".into(), "じれつ".into(), "d".into()),
            DictionaryWord::new("炎炎".into(), "えんえん".into(), "d".into()),
            DictionaryWord::new("城".into(), "しろ".into(), "d".into()),
            DictionaryWord::new("\rb".into(), "あーるびー".into(), "d".into()),
        ];
        let parser = Parser::try_new(dic_words)?;
        let text = "|あ《い漢字《かんじ》\r\n文字列あ葛\u{E0100}城あ|大砲(たいほう)a\rb炎炎炎  \t\u{3000}\u{3000}\n|漢\n字《かんじ》";
        let per_char: Vec<&str> = text
            .char_indices()
            .map(|(i, c)| &text[i..i + c.len_utf8()])
            .collect();
        let mut chunks_with_empties = Vec::with_capacity(per_char.len() * 2 + 1);
        chunks_with_empties.push("");
        for ch in per_char {
            chunks_with_empties.push(ch);
            chunks_with_empties.push("");
        }

        let chunked_actual: Vec<_> = parser
            .parse_iter(ChunkedStr {
                chunks: &chunks_with_empties,
            })
            .map(|f| (f.fragment().clone(), f.phrase().to_string()))
            .collect();
        let str_expected: Vec<_> = parser
            .parse_iter(text)
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        assert_that!(chunked_actual, eq(&str_expected));
        Ok(())
    }

    #[gtest]
    fn parse_ropey_subslice_matches_str() -> std::result::Result<(), Error> {
        let kokoro = include_str!("../../benches/test_data/kokoro_utf8.txt");
        let parser = Parser::try_new(vec![
            DictionaryWord::new("先生".into(), "せんせい".into(), "師".into()),
            DictionaryWord::new("鎌倉".into(), "かまくら".into(), "地名".into()),
            DictionaryWord::new("茶屋".into(), "ちゃや".into(), "茶店".into()),
        ])?;
        let rope = ropey::Rope::from_str(kokoro);
        let start = rope.char_to_byte(1000);
        let end = rope.char_to_byte(20000);
        let sub_rope = rope.byte_slice(start..end);
        let sub_str = &kokoro[start..end];
        assert_that!(sub_rope.chunks().count(), gt(1));

        let rope_actual: Vec<_> = parser
            .parse_iter(RopeSliceInput(sub_rope))
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();
        let str_expected: Vec<_> = parser
            .parse_iter(sub_str)
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        assert_that!(rope_actual, eq(&str_expected));
        Ok(())
    }

    #[gtest]
    fn parse_with_located_span_works() -> std::result::Result<(), Error> {
        let text = "大砲を撃て\n😀e\u{0301}漢字《かんじ》\r\n|大砲(たいほう) ";
        let parser = Parser::try_new(words())?;

        let actual: Vec<_> = parser.parse_iter(LocatedSpan::new(text)).collect();
        let expected_str: Vec<_> = parser
            .parse_iter(text)
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        let actual_text: Vec<_> = actual
            .iter()
            .map(|f| {
                (
                    f.fragment().input().to_string(),
                    f.phrase().map(|s| s.input(), |dw| *dw).to_string(),
                )
            })
            .collect();
        assert_that!(actual_text, eq(&expected_str));

        let actual_ranges: Vec<_> = actual
            .iter()
            .map(|f| {
                let s = f.fragment();
                (
                    s.input(),
                    s.range_byte(),
                    s.range_utf16(),
                    s.range_utf32(),
                    s.range_grapheme(),
                )
            })
            .collect();
        assert_that!(
            actual_ranges,
            eq(&vec![
                ("大砲", 0..6, 0..2, 0..2, 0..2),
                ("を撃て", 6..15, 2..5, 2..5, 2..5),
                ("\n", 15..16, 5..6, 5..6, 5..6),
                ("😀e\u{0301}", 16..23, 6..10, 6..9, 6..8),
                ("漢字《かんじ》", 23..44, 10..17, 9..16, 8..15),
                ("\r\n", 44..46, 17..19, 16..18, 15..16),
                ("|大砲(たいほう)", 46..67, 19..28, 18..27, 16..25),
                (" ", 67..68, 28..29, 27..28, 25..26),
            ])
        );

        let Phrase::Ruby(kanji_ruby) = actual[4].phrase() else {
            panic!("expected kanji ruby phrase");
        };
        assert_that!(kanji_ruby.target().input(), eq("漢字"));
        assert_that!(kanji_ruby.target().range_byte(), eq(&(23..29)));
        assert_that!(kanji_ruby.target().range_utf16(), eq(&(10..12)));
        assert_that!(kanji_ruby.target().range_utf32(), eq(&(9..11)));
        assert_that!(kanji_ruby.target().range_grapheme(), eq(&(8..10)));
        assert_that!(kanji_ruby.ruby().input(), eq("かんじ"));
        assert_that!(kanji_ruby.ruby().range_byte(), eq(&(32..41)));
        assert_that!(kanji_ruby.ruby().range_utf16(), eq(&(13..16)));
        assert_that!(kanji_ruby.ruby().range_utf32(), eq(&(12..15)));
        assert_that!(kanji_ruby.ruby().range_grapheme(), eq(&(11..14)));

        let Phrase::Ruby(inst_ruby) = actual[6].phrase() else {
            panic!("expected instruction ruby phrase");
        };
        assert_that!(inst_ruby.target().input(), eq("大砲"));
        assert_that!(inst_ruby.target().range_byte(), eq(&(47..53)));
        assert_that!(inst_ruby.target().range_utf16(), eq(&(20..22)));
        assert_that!(inst_ruby.target().range_utf32(), eq(&(19..21)));
        assert_that!(inst_ruby.target().range_grapheme(), eq(&(17..19)));
        assert_that!(inst_ruby.ruby().input(), eq("たいほう"));
        assert_that!(inst_ruby.ruby().range_byte(), eq(&(54..66)));
        assert_that!(inst_ruby.ruby().range_utf16(), eq(&(23..27)));
        assert_that!(inst_ruby.ruby().range_utf32(), eq(&(22..26)));
        assert_that!(inst_ruby.ruby().range_grapheme(), eq(&(20..24)));

        Ok(())
    }

    #[gtest]
    fn parse_with_rich_located_span_works() -> std::result::Result<(), Error> {
        let text = "大砲を撃て\n😀e\u{0301}漢字《かんじ》\r\n|大砲(たいほう) ";
        let parser = Parser::try_new(words())?;

        let actual: Vec<_> = parser.parse_iter(RichLocatedSpan::new(text)).collect();
        let expected_str: Vec<_> = parser
            .parse_iter(text)
            .map(|f| (f.fragment().to_string(), f.phrase().to_string()))
            .collect();

        let actual_text: Vec<_> = actual
            .iter()
            .map(|f| {
                (
                    f.fragment().input().to_string(),
                    f.phrase().map(|s| s.input(), |dw| *dw).to_string(),
                )
            })
            .collect();
        assert_that!(actual_text, eq(&expected_str));

        let actual_locations: Vec<_> = actual
            .iter()
            .map(|f| {
                let s = f.fragment();
                (
                    s.input(),
                    s.line_index(),
                    s.range_byte(),
                    s.range_line_byte(),
                    s.range_utf16(),
                    s.range_line_utf16(),
                    s.range_utf32(),
                    s.range_line_utf32(),
                    s.range_grapheme(),
                    s.range_line_grapheme(),
                )
            })
            .collect();
        assert_that!(
            actual_locations,
            eq(&vec![
                ("大砲", 0, 0..6, 0..6, 0..2, 0..2, 0..2, 0..2, 0..2, 0..2),
                (
                    "を撃て",
                    0,
                    6..15,
                    6..15,
                    2..5,
                    2..5,
                    2..5,
                    2..5,
                    2..5,
                    2..5
                ),
                (
                    "\n",
                    0,
                    15..16,
                    15..16,
                    5..6,
                    5..6,
                    5..6,
                    5..6,
                    5..6,
                    5..6
                ),
                (
                    "😀e\u{0301}",
                    1,
                    16..23,
                    0..7,
                    6..10,
                    0..4,
                    6..9,
                    0..3,
                    6..8,
                    0..2
                ),
                (
                    "漢字《かんじ》",
                    1,
                    23..44,
                    7..28,
                    10..17,
                    4..11,
                    9..16,
                    3..10,
                    8..15,
                    2..9
                ),
                (
                    "\r\n",
                    1,
                    44..46,
                    28..30,
                    17..19,
                    11..13,
                    16..18,
                    10..12,
                    15..16,
                    9..10
                ),
                (
                    "|大砲(たいほう)",
                    2,
                    46..67,
                    0..21,
                    19..28,
                    0..9,
                    18..27,
                    0..9,
                    16..25,
                    0..9
                ),
                (
                    " ",
                    2,
                    67..68,
                    21..22,
                    28..29,
                    9..10,
                    27..28,
                    9..10,
                    25..26,
                    9..10
                ),
            ])
        );

        let Phrase::Ruby(kanji_ruby) = actual[4].phrase() else {
            panic!("expected kanji ruby phrase");
        };
        assert_that!(kanji_ruby.target().input(), eq("漢字"));
        assert_that!(kanji_ruby.target().line_index(), eq(1));
        assert_that!(kanji_ruby.target().range_byte(), eq(&(23..29)));
        assert_that!(kanji_ruby.target().range_line_byte(), eq(&(7..13)));
        assert_that!(kanji_ruby.target().range_utf16(), eq(&(10..12)));
        assert_that!(kanji_ruby.target().range_line_utf16(), eq(&(4..6)));
        assert_that!(kanji_ruby.target().range_utf32(), eq(&(9..11)));
        assert_that!(kanji_ruby.target().range_line_utf32(), eq(&(3..5)));
        assert_that!(kanji_ruby.target().range_grapheme(), eq(&(8..10)));
        assert_that!(kanji_ruby.target().range_line_grapheme(), eq(&(2..4)));

        assert_that!(kanji_ruby.ruby().input(), eq("かんじ"));
        assert_that!(kanji_ruby.ruby().line_index(), eq(1));
        assert_that!(kanji_ruby.ruby().range_byte(), eq(&(32..41)));
        assert_that!(kanji_ruby.ruby().range_line_byte(), eq(&(16..25)));
        assert_that!(kanji_ruby.ruby().range_utf16(), eq(&(13..16)));
        assert_that!(kanji_ruby.ruby().range_line_utf16(), eq(&(7..10)));
        assert_that!(kanji_ruby.ruby().range_utf32(), eq(&(12..15)));
        assert_that!(kanji_ruby.ruby().range_line_utf32(), eq(&(6..9)));
        assert_that!(kanji_ruby.ruby().range_grapheme(), eq(&(11..14)));
        assert_that!(kanji_ruby.ruby().range_line_grapheme(), eq(&(5..8)));

        let Phrase::Ruby(inst_ruby) = actual[6].phrase() else {
            panic!("expected instruction ruby phrase");
        };
        assert_that!(inst_ruby.target().input(), eq("大砲"));
        assert_that!(inst_ruby.target().line_index(), eq(2));
        assert_that!(inst_ruby.target().range_byte(), eq(&(47..53)));
        assert_that!(inst_ruby.target().range_line_byte(), eq(&(1..7)));
        assert_that!(inst_ruby.target().range_utf16(), eq(&(20..22)));
        assert_that!(inst_ruby.target().range_line_utf16(), eq(&(1..3)));
        assert_that!(inst_ruby.target().range_utf32(), eq(&(19..21)));
        assert_that!(inst_ruby.target().range_line_utf32(), eq(&(1..3)));
        assert_that!(inst_ruby.target().range_grapheme(), eq(&(17..19)));
        assert_that!(inst_ruby.target().range_line_grapheme(), eq(&(1..3)));

        assert_that!(inst_ruby.ruby().input(), eq("たいほう"));
        assert_that!(inst_ruby.ruby().line_index(), eq(2));
        assert_that!(inst_ruby.ruby().range_byte(), eq(&(54..66)));
        assert_that!(inst_ruby.ruby().range_line_byte(), eq(&(8..20)));
        assert_that!(inst_ruby.ruby().range_utf16(), eq(&(23..27)));
        assert_that!(inst_ruby.ruby().range_line_utf16(), eq(&(4..8)));
        assert_that!(inst_ruby.ruby().range_utf32(), eq(&(22..26)));
        assert_that!(inst_ruby.ruby().range_line_utf32(), eq(&(4..8)));
        assert_that!(inst_ruby.ruby().range_grapheme(), eq(&(20..24)));
        assert_that!(inst_ruby.ruby().range_line_grapheme(), eq(&(4..8)));

        Ok(())
    }
}
