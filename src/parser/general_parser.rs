use std::marker::PhantomData;

use winnow::{
    Parser,
    combinator::alt,
    stream::{Compare, SliceLen, Stream, StreamIsPartial},
};

use crate::{
    DictionaryPhrase, Error, Phrase, PlainPhrase, PreparedDictionary,
    dictionary::DictionaryWord,
    parser::{
        ParsedFragment, Result,
        combinators::{new_line, space, tab, zenkaku_space},
        context_parser::ContextParser,
        parse_dictionary::DoubleArrayDictionary,
    },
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
    WD: Clone + DictionaryWordContainer,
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
    ) -> impl Iterator<Item = ParsedFragment<S::Slice, &'a WD>>
    where
        S: StreamIsPartial + Stream<Token = char> + Compare<&'static str>,
        S::Slice: Clone + SliceLen,
        CP: ContextParser<'a, S, WD>,
    {
        GeneralParseIter {
            text,
            dictionary: &self.dictionary,
            plain_cache: None,
            next_phrase: None,
            _cp: PhantomData::<CP>,
        }
    }
}

pub struct GeneralParseIter<'a, CP, S, WD>
where
    S: StreamIsPartial + Stream<Token = char> + Compare<&'static str>,
    S::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, S, WD>,
{
    text: S,
    dictionary: &'a DoubleArrayDictionary<WD>,
    plain_cache: Option<S::Checkpoint>,
    next_phrase: Option<ParsedFragment<S::Slice, &'a WD>>,
    _cp: PhantomData<CP>,
}

impl<'a, CP, S, WD> GeneralParseIter<'a, CP, S, WD>
where
    S: StreamIsPartial + Stream<Token = char> + Compare<&'static str>,
    S::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, S, WD>,
{
    #[inline]
    fn parse_high_priority_once(&mut self) -> Option<ParsedFragment<S::Slice, &'a WD>> {
        alt((CP::parse, new_line, space, zenkaku_space, tab))
            .parse_next(&mut self.text)
            .ok()
    }

    #[inline]
    fn parse_part_once(&mut self) -> Option<ParsedFragment<S::Slice, &'a WD>> {
        if let Some(r) = self.parse_high_priority_once() {
            Some(r)
        } else {
            self.parse_dictionary_phrase_once()
        }
    }
    #[inline]
    fn parse_once(&mut self) -> (Option<ParsedFragment<S::Slice, &'a WD>>, ParseStatus) {
        if let Some(next) = self.next_phrase.take() {
            (Some(next), ParseStatus::Progress)
        } else {
            let before_token = self.text.checkpoint();
            if let Some(phrase) = self.parse_part_once() {
                if let Some(plain) = self.plain_cache.take() {
                    let before_from = self.text.offset_from(&before_token);
                    let len = self.text.offset_from(&plain) - before_from;
                    self.text.reset(&plain);
                    let plain = self.text.next_slice(len);
                    let _ = self.text.next_slice(before_from);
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
            } else {
                if self.plain_cache.is_none()
                    && let Some(_) = self.text.peek_token()
                {
                    self.plain_cache = Some(self.text.checkpoint());
                }
                if self.text.next_token().is_some() {
                    (None, ParseStatus::Progress)
                } else if let Some(plain) = &self.plain_cache {
                    let len = self.text.offset_from(plain);
                    self.text.reset(plain);
                    let plain = self.text.next_slice(len);
                    self.plain_cache = None;
                    (
                        Some(ParsedFragment::new(
                            plain.clone(),
                            Phrase::new_plain(PlainPhrase::new(plain)),
                        )),
                        ParseStatus::Progress,
                    )
                } else {
                    (None, ParseStatus::End)
                }
            }
        }
    }

    #[inline]
    fn parse_dictionary_phrase_once(&mut self) -> Option<ParsedFragment<S::Slice, &'a WD>> {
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
    S: StreamIsPartial + Stream<Token = char> + Compare<&'static str>,
    S::Slice: Clone + SliceLen,
    WD: DictionaryWordContainer,
    CP: ContextParser<'a, S, WD>,
{
    type Item = ParsedFragment<S::Slice, &'a WD>;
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
