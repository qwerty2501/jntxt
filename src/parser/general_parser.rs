use std::marker::PhantomData;

use winnow::stream::{Offset, SliceLen, Stream};

use crate::{
    DictionaryPhrase, Error, Phrase, PlainPhrase, PreparedDictionary, TextInput,
    dictionary::DictionaryWord,
    parser::{
        ParsedFragment, Result,
        combinators::{
            is_new_line_escape, is_space, is_tab, is_zenkaku_space, new_line, space, tab,
            zenkaku_space,
        },
        context_parser::ContextParser,
        parse_dictionary::DoubleArrayDictionary,
    },
    text_input::Cursor,
};

pub(crate) struct GeneralParser<WD>
where
    WD: DictionaryWordContainer,
{
    dictionary: DoubleArrayDictionary<WD>,
}

impl<X> Default for GeneralParser<DictionaryWord<X>> {
    fn default() -> Self {
        Self {
            dictionary: DoubleArrayDictionary::default(),
        }
    }
}

impl<WD> TryFrom<PreparedDictionary<WD>> for GeneralParser<WD>
where
    WD: DictionaryWordContainer,
{
    type Error = Error;
    fn try_from(value: PreparedDictionary<WD>) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            dictionary: DoubleArrayDictionary::try_from(value)?,
        })
    }
}

impl<X> GeneralParser<DictionaryWord<X>> {
    pub(crate) fn try_new(
        words: impl Into<Vec<DictionaryWord<X>>>,
    ) -> Result<GeneralParser<DictionaryWord<X>>> {
        let words = words.into();
        Ok(GeneralParser {
            dictionary: DoubleArrayDictionary::<DictionaryWord<X>>::try_new(words)?,
        })
    }
}

impl<WD> GeneralParser<WD>
where
    WD: DictionaryWordContainer,
{
    pub fn parse_iter<'a, S, CP>(
        &'a self,
        text: S,
    ) -> impl Iterator<Item = ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>>
    where
        S: TextInput<'a>,
        <Cursor<'a, S> as Stream>::Slice: Clone + SliceLen,
        CP: ContextParser<'a, Cursor<'a, S>, WD>,
    {
        GeneralParseIter {
            text: Cursor::new(text),
            dictionary: &self.dictionary,
            plain_cache: None,
            next_phrase: None,
            skip_cp_remaining: 0,
            _cp: PhantomData::<CP>,
        }
    }
}

pub struct GeneralParseIter<'a, CP, S, WD>
where
    S: TextInput<'a>,
    <Cursor<'a, S> as Stream>::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, Cursor<'a, S>, WD>,
{
    text: Cursor<'a, S>,
    dictionary: &'a DoubleArrayDictionary<WD>,
    plain_cache: Option<<Cursor<'a, S> as Stream>::Checkpoint>,
    next_phrase: Option<ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>>,
    skip_cp_remaining: usize,
    _cp: PhantomData<CP>,
}

impl<'a, CP, S, WD> GeneralParseIter<'a, CP, S, WD>
where
    S: TextInput<'a>,
    <Cursor<'a, S> as Stream>::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, Cursor<'a, S>, WD>,
{
    #[inline]
    fn parse_high_priority_with_first(
        &mut self,
        first: char,
    ) -> Option<ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>> {
        if is_new_line_escape(first) {
            new_line(&mut self.text).ok()
        } else if is_space(first) {
            space(&mut self.text).ok()
        } else if is_zenkaku_space(first) {
            zenkaku_space(&mut self.text).ok()
        } else if is_tab(first) {
            tab(&mut self.text).ok()
        } else if self.skip_cp_remaining == 0 && CP::maybe_starts_with(&first) {
            match CP::parse_with_first_or_skip(&mut self.text, first) {
                Ok(phrase) => Some(phrase),
                Err(skip_len) => {
                    self.skip_cp_remaining = skip_len;
                    None
                }
            }
        } else {
            None
        }
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    fn yield_phrase(
        &mut self,
        phrase: ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>,
    ) -> (
        Option<ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>>,
        ParseStatus,
    ) {
        let consumed = phrase.fragment().slice_len();
        self.skip_cp_remaining = self.skip_cp_remaining.saturating_sub(consumed);
        if let Some(plain) = self.plain_cache.take() {
            let len = self.text.offset_from(&plain) - consumed;
            self.text.reset(&plain);
            let plain = self.text.next_slice(len);
            let _ = self.text.next_slice(consumed);
            self.next_phrase = Some(phrase);
            (
                Some(ParsedFragment::new(
                    plain.clone(),
                    Phrase::new_plain(PlainPhrase::new(plain)),
                )),
                ParseStatus::Progress,
            )
        } else {
            (Some(phrase), ParseStatus::Progress)
        }
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    fn parse_once(
        &mut self,
    ) -> (
        Option<ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>>,
        ParseStatus,
    ) {
        if let Some(next) = self.next_phrase.take() {
            return (Some(next), ParseStatus::Progress);
        }

        let Some(first) = self.text.peek_token() else {
            return if let Some(plain) = self.plain_cache.take() {
                let len = self.text.offset_from(&plain);
                self.text.reset(&plain);
                let plain = self.text.next_slice(len);
                (
                    Some(ParsedFragment::new(
                        plain.clone(),
                        Phrase::new_plain(PlainPhrase::new(plain)),
                    )),
                    ParseStatus::Progress,
                )
            } else {
                (None, ParseStatus::End)
            };
        };

        if let Some(phrase) = self
            .parse_high_priority_with_first(first)
            .or_else(|| self.parse_dictionary_phrase_once())
        {
            let is_new_line = matches!(phrase.phrase(), Phrase::NewLine(_));
            let result = self.yield_phrase(phrase);
            if is_new_line {
                self.text.new_line();
            }
            result
        } else {
            if self.plain_cache.is_none() {
                self.plain_cache = Some(self.text.checkpoint());
            }
            if self.skip_cp_remaining > 0 {
                let before = self.text.checkpoint();
                let _ = self.text.next_token();
                let consumed = self.text.offset_from(&before);
                self.skip_cp_remaining = self.skip_cp_remaining.saturating_sub(consumed);
            } else {
                let _ = self.text.next_token();
            }
            (None, ParseStatus::Progress)
        }
    }

    #[inline]
    fn parse_dictionary_phrase_once(
        &mut self,
    ) -> Option<ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>> {
        if let Some(word) = self.dictionary.get(&self.text) {
            let fragment = self.text.next_slice(word.input_len());
            Some(ParsedFragment::new(
                fragment.clone(),
                Phrase::new_dictionary_word(DictionaryPhrase::new(fragment, word)),
            ))
        } else {
            None
        }
    }
}

#[derive(PartialEq)]
enum ParseStatus {
    Progress,
    End,
}

impl<'a, CP, S, WD> Iterator for GeneralParseIter<'a, CP, S, WD>
where
    S: TextInput<'a>,
    <Cursor<'a, S> as Stream>::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, Cursor<'a, S>, WD>,
{
    type Item = ParsedFragment<<Cursor<'a, S> as Stream>::Slice, &'a WD>;
    fn next(&mut self) -> Option<Self::Item> {
        while let (phrase, status) = self.parse_once()
            && status == ParseStatus::Progress
        {
            if phrase.is_some() {
                return phrase;
            }
        }
        None
    }
}

pub trait CharacterSize {}

pub struct ByteCharacterSize;
impl CharacterSize for ByteCharacterSize {}

pub trait DictionaryWordContainer {
    type Extra;
    type CharacterSize: CharacterSize;
    fn word(&self) -> &DictionaryWord<Self::Extra>;
    fn input_len(&self) -> usize;
}

impl<X> DictionaryWordContainer for DictionaryWord<X> {
    type Extra = X;
    type CharacterSize = ByteCharacterSize;
    fn word(&self) -> &DictionaryWord<X> {
        self
    }
    fn input_len(&self) -> usize {
        self.key().len()
    }
}
