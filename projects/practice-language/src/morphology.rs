pub mod portuguese;
pub mod spanish;

use crate::domain::{
    CefrLevel, ConjugatedForm, Infinitive, Language, PersonNumber, StemGroup, TenseMood,
    VerbCategory,
};

/// A single generated, classified conjugation slot for a verb.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedConjugation {
    pub tense: TenseMood,
    pub person: PersonNumber,
    pub category: VerbCategory,
    pub form: ConjugatedForm,
}

/// A verb together with all of its active ground-truth conjugation slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedVerb {
    pub language: Language,
    pub infinitive: Infinitive,
    pub cefr_level: CefrLevel,
    pub stem_group: StemGroup,
    pub is_reflexive: bool,
    pub conjugations: Vec<GeneratedConjugation>,
}

/// Replaces the last occurrence of `needle` in `haystack` with `replacement`.
pub(crate) fn replace_last(haystack: &str, needle: &str, replacement: &str) -> Option<String> {
    let idx = haystack.rfind(needle)?;
    let mut out = String::with_capacity(haystack.len() - needle.len() + replacement.len());
    out.push_str(&haystack[..idx]);
    out.push_str(replacement);
    out.push_str(&haystack[idx + needle.len()..]);
    Some(out)
}
