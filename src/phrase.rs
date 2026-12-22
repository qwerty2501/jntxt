use std::fmt::Display;

use derive_getters::Getters;
use derive_new::new;
use serde::{Deserialize, Serialize};

use crate::DictionaryWord;

#[derive(new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Phrase<S = String, DW = DictionaryWord> {
    Ruby(RubyPhrase<S>),
    DictionaryWord(DictionaryPhrase<S, DW>),
    NewLine(NewLinePhrase),
    WhiteSpace(WhiteSpacePhrase),
    Plain(PlainPhrase<S>),
}

impl<S: ToOwned + ?Sized, DW: ToOwned + ?Sized> Phrase<&S, &DW> {
    pub fn materialize(&self) -> Phrase<S::Owned, DW::Owned> {
        self.map(|s| (*s).to_owned(), |dw| (*dw).to_owned())
    }
}

impl<S, DW> Phrase<S, DW> {
    pub fn map<NS, NDW>(
        &self,
        mut map_s: impl FnMut(&S) -> NS,
        mut map_dw: impl FnMut(&DW) -> NDW,
    ) -> Phrase<NS, NDW> {
        match self {
            Self::Ruby(ruby) => Phrase::<NS, NDW>::Ruby(RubyPhrase::<NS>::new(
                map_s(ruby.target()),
                map_s(ruby.ruby()),
                *ruby.ruby_type(),
            )),
            Self::Plain(plain) => {
                Phrase::<NS, NDW>::Plain(PlainPhrase::<NS>::new(map_s(plain.target())))
            }
            Self::DictionaryWord(dw) => {
                Phrase::<NS, NDW>::DictionaryWord(DictionaryPhrase::<NS, NDW>::new(
                    map_s(dw.target()),
                    map_dw(dw.word()),
                ))
            }
            Self::NewLine(nl) => Phrase::<NS, NDW>::NewLine(nl.to_owned()),
            Self::WhiteSpace(ws) => Phrase::<NS, NDW>::WhiteSpace(ws.to_owned()),
        }
    }
}

pub type PhraseRef<'a, S = str, DW = DictionaryWord> = Phrase<&'a S, &'a DW>;

impl<S: Display, DW> Display for Phrase<S, DW> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ruby(p) => p.fmt(f),
            Self::DictionaryWord(dw) => dw.fmt(f),
            Self::NewLine(nl) => nl.fmt(f),
            Self::WhiteSpace(ws) => ws.fmt(f),
            Self::Plain(pl) => pl.fmt(f),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum RubyType {
    Instruction,
    KanjiWithRuby,
}

#[derive(Getters, new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct RubyPhrase<S> {
    target: S,
    ruby: S,
    ruby_type: RubyType,
}

impl<S: Display> Display for RubyPhrase<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.ruby_type {
            RubyType::Instruction => {
                f.write_str("|")?;
                self.target.fmt(f)?;
                f.write_str("《")?;
                self.ruby.fmt(f)?;
                f.write_str("》")
            }
            RubyType::KanjiWithRuby => {
                self.target.fmt(f)?;
                f.write_str("《")?;
                self.ruby.fmt(f)?;
                f.write_str("》")
            }
        }
    }
}

#[derive(Getters, new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct DictionaryPhrase<S, DW> {
    target: S,
    word: DW,
}

impl<S: Display, DW> Display for DictionaryPhrase<S, DW> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.target.fmt(f)
    }
}

#[derive(Getters, new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct PlainPhrase<S> {
    target: S,
}

impl<S: Display> Display for PlainPhrase<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.target.fmt(f)
    }
}

#[derive(Copy, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum NewLineType {
    Lf,
    CrLf,
}

#[derive(Getters, new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct NewLinePhrase {
    new_line_type: NewLineType,
}
impl Display for NewLinePhrase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.new_line_type {
            NewLineType::Lf => f.write_str("\n"),
            NewLineType::CrLf => f.write_str("\r\n"),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum WhiteSpaceType {
    Space,
    ZenkakuSpace,
    Tab,
}

#[derive(Getters, new, Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct WhiteSpacePhrase {
    count: usize,
    white_space_type: WhiteSpaceType,
}

impl Display for WhiteSpacePhrase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self.white_space_type {
            WhiteSpaceType::Space => " ",
            WhiteSpaceType::Tab => "\t",
            WhiteSpaceType::ZenkakuSpace => "　",
        };
        for _ in 0..self.count {
            f.write_str(s)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::DictionaryWord;

    use super::*;
    use googletest::prelude::*;
    use rstest::*;

    #[gtest]
    #[rstest]
    #[case(WhiteSpacePhrase::new(3, WhiteSpaceType::Space), "   ")]
    #[case(WhiteSpacePhrase::new(4, WhiteSpaceType::ZenkakuSpace), "　　　　")]
    #[case(WhiteSpacePhrase::new(2, WhiteSpaceType::Tab), "\t\t")]
    fn white_space_phrase_display_works(#[case] ws: WhiteSpacePhrase, #[case] expected: &str) {
        assert_that!(ws.to_string(), eq(expected));
    }

    #[gtest]
    #[rstest]
    #[case(NewLinePhrase::new(NewLineType::Lf), "\n")]
    #[case(NewLinePhrase::new(NewLineType::CrLf), "\r\n")]
    fn new_line_phrase_display_works(#[case] nl: NewLinePhrase, #[case] expected: &str) {
        assert_that!(nl.to_string(), eq(expected));
    }

    #[gtest]
    #[rstest]
    #[case(PlainPhrase::<&str>::new("あいうえお"), "あいうえお")]
    #[case(PlainPhrase::<&str>::new("漢字"), "漢字")]
    fn plain_phrase_display_works(#[case] p: PlainPhrase<&str>, #[case] expected: &str) {
        assert_that!(p.to_string(), eq(expected));
    }
    #[gtest]
    #[rstest]
    #[case(DictionaryPhrase::<&str, DictionaryWord>::new("あいうえお",DictionaryWord::new("key".into(),"ruby".into(),"desc".into())), "あいうえお")]
    fn dictionary_phrase_display_works(
        #[case] dp: DictionaryPhrase<&str, DictionaryWord>,
        #[case] expected: &str,
    ) {
        assert_that!(dp.to_string(), eq(expected));
    }

    #[gtest]
    #[rstest]
    #[case(RubyPhrase::<&str>::new("あいうえお","ｱｲｳｴｵ",RubyType::Instruction), "|あいうえお《ｱｲｳｴｵ》")]
    #[case(RubyPhrase::<&str>::new("漢字","かんじ",RubyType::Instruction), "|漢字《かんじ》")]
    #[case(RubyPhrase::<&str>::new("漢字","かんじ",RubyType::KanjiWithRuby), "漢字《かんじ》")]
    fn ruby_phrase_display_works(#[case] p: RubyPhrase<&str>, #[case] expected: &str) {
        assert_that!(p.to_string(), eq(expected));
    }

    #[gtest]
    #[rstest]
    #[case(Phrase::new_ruby(RubyPhrase::<&str>::new("あいうえお","ｱｲｳｴｵ",RubyType::Instruction)), "|あいうえお《ｱｲｳｴｵ》")]
    #[case(Phrase::new_dictionary_word(DictionaryPhrase::<&str, DictionaryWord>::new("あいうえお",DictionaryWord::new("key".into(),"ruby".into(),"desc".into()))), "あいうえお")]
    #[case(Phrase::new_new_line(NewLinePhrase::new(NewLineType::Lf)), "\n")]
    #[case(
        Phrase::new_white_space(WhiteSpacePhrase::new(3, WhiteSpaceType::Tab)),
        "\t\t\t"
    )]
    #[case(Phrase::new_plain(PlainPhrase::<&str>::new("あいうえお")), "あいうえお")]
    fn phrase_display_works(#[case] p: Phrase<&str, DictionaryWord>, #[case] expected: &str) {
        assert_that!(p.to_string(), eq(expected));
    }

    #[gtest]
    fn materialize_works() {
        let p = PhraseRef::<str, DictionaryWord>::new_plain(PlainPhrase::<&str>::new("hoge"));
        let pp: Phrase<String, DictionaryWord> = p.materialize();
        assert_that!(
            pp,
            eq(&Phrase::<String, DictionaryWord>::new_plain(
                PlainPhrase::new("hoge".into())
            ))
        );
        let r = PhraseRef::<str, DictionaryWord>::new_ruby(RubyPhrase::<&str>::new(
            "本文",
            "ふりがな",
            RubyType::Instruction,
        ));
        let rp = r.materialize();
        assert_that!(
            rp,
            eq(&Phrase::<String, DictionaryWord>::new_ruby(
                RubyPhrase::new("本文".into(), "ふりがな".into(), RubyType::Instruction)
            ))
        );
        let r2 = PhraseRef::<str, DictionaryWord>::new_ruby(RubyPhrase::<&str>::new(
            "本文",
            "ふりがな",
            RubyType::KanjiWithRuby,
        ));
        let r2p = r2.materialize();
        assert_that!(
            r2p,
            eq(&Phrase::<String, DictionaryWord>::new_ruby(
                RubyPhrase::new("本文".into(), "ふりがな".into(), RubyType::KanjiWithRuby)
            ))
        );

        let dw = DictionaryWord::new("word".into(), "ruby".into(), "description".into());
        let d = PhraseRef::<str, DictionaryWord>::new_dictionary_word(DictionaryPhrase::<
            &str,
            &DictionaryWord,
        >::new("word", &dw));
        let dp = d.materialize();
        assert_that!(
            dp,
            eq(&Phrase::<String, DictionaryWord>::new_dictionary_word(
                DictionaryPhrase::<String, DictionaryWord>::new("word".into(), dw.clone())
            ),)
        );

        let n = PhraseRef::<str, DictionaryWord>::new_new_line(NewLinePhrase::new(NewLineType::Lf));
        let np = n.materialize();

        assert_that!(
            np,
            eq(&Phrase::<String, DictionaryWord>::new_new_line(
                NewLinePhrase::new(NewLineType::Lf)
            ))
        );

        let ws = PhraseRef::<str, DictionaryWord>::new_white_space(WhiteSpacePhrase::new(
            3,
            WhiteSpaceType::Space,
        ));
        let wsp = ws.materialize();
        assert_that!(
            wsp,
            eq(&Phrase::<String, DictionaryWord>::new_white_space(
                WhiteSpacePhrase::new(3, WhiteSpaceType::Space)
            ))
        );
    }
}
