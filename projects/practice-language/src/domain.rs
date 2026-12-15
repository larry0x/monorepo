use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Errors raised when constructing invalid domain values.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("identifier must be positive, got {0}")]
    NonPositiveId(i64),
    #[error("unknown language identifier: {0}")]
    UnknownLanguage(i64),
    #[error("unknown CEFR level identifier: {0}")]
    UnknownCefrLevel(i64),
    #[error("unknown stem group identifier: {0}")]
    UnknownStemGroup(i64),
    #[error("unknown tense-mood identifier: {0}")]
    UnknownTenseMood(i64),
    #[error("unknown person-number identifier: {0}")]
    UnknownPersonNumber(i64),
    #[error("unknown verb category identifier: {0}")]
    UnknownVerbCategory(i64),
    #[error("unknown question mode identifier: {0}")]
    UnknownQuestionMode(i64),
    #[error("invalid infinitive: {0}")]
    InvalidInfinitive(String),
    #[error("invalid conjugated form: {0}")]
    InvalidConjugatedForm(String),
    #[error("tense-mood {tense:?} does not belong to language {language:?}")]
    TenseLanguageMismatch {
        language: Language,
        tense: TenseMood,
    },
    #[error("unknown language slug: {0}")]
    UnknownLanguageSlug(String),
    #[error("unsupported session length {0}; expected 20, 50, or 100")]
    InvalidSessionLength(usize),
    #[error("at least one tense-mood and verb-category entry must be selected")]
    EmptyCategorySelection,
    #[error("invalid category selection bitmask {mask:#x} for language {language:?}")]
    InvalidCategoryMask { language: Language, mask: u64 },
}

/// Supported practice languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    PortuguesePt,
    SpanishEs,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::PortuguesePt, Self::SpanishEs];

    pub const fn id(self) -> i64 {
        match self {
            Self::PortuguesePt => 1,
            Self::SpanishEs => 2,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::PortuguesePt),
            2 => Ok(Self::SpanishEs),
            other => Err(DomainError::UnknownLanguage(other)),
        }
    }

    pub const fn bcp47_code(self) -> &'static str {
        match self {
            Self::PortuguesePt => "pt-PT",
            Self::SpanishEs => "es-ES",
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::PortuguesePt => "pt-pt",
            Self::SpanishEs => "es-es",
        }
    }

    pub const fn api_key(self) -> &'static str {
        match self {
            Self::PortuguesePt => "portuguese-pt",
            Self::SpanishEs => "spanish-es",
        }
    }

    pub fn from_slug(slug: &str) -> Result<Self, DomainError> {
        match slug {
            "pt-pt" | "portuguese-pt" => Ok(Self::PortuguesePt),
            "es-es" | "spanish-es" => Ok(Self::SpanishEs),
            other => Err(DomainError::UnknownLanguageSlug(other.to_owned())),
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::PortuguesePt => "Português europeu",
            Self::SpanishEs => "Español de España",
        }
    }

    pub const fn accent_characters(self) -> &'static [char] {
        match self {
            Self::PortuguesePt => &['á', 'à', 'â', 'ã', 'ç', 'é', 'ê', 'í', 'ó', 'ô', 'õ', 'ú'],
            Self::SpanishEs => &['á', 'é', 'í', 'ñ', 'ó', 'ú', 'ü'],
        }
    }

    pub const fn tenses(self) -> &'static [TenseMood] {
        match self {
            Self::PortuguesePt => TenseMood::PORTUGUESE_A1_A2,
            Self::SpanishEs => TenseMood::SPANISH_A1_A2,
        }
    }
}

/// Vocabulary difficulty level under the Common European Framework of Reference for Languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CefrLevel {
    A1,
    A2,
}

impl CefrLevel {
    pub const fn id(self) -> i64 {
        match self {
            Self::A1 => 1,
            Self::A2 => 2,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::A1),
            2 => Ok(Self::A2),
            other => Err(DomainError::UnknownCefrLevel(other)),
        }
    }

    /// Returns true when this level is within the cumulative ceiling `max`.
    pub const fn is_within(self, max: Self) -> bool {
        self.id() <= max.id()
    }
}

/// Conjugation stem group of a verb infinitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StemGroup {
    Ar,
    Er,
    Ir,
}

impl StemGroup {
    pub const fn id(self) -> i64 {
        match self {
            Self::Ar => 1,
            Self::Er => 2,
            Self::Ir => 3,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::Ar),
            2 => Ok(Self::Er),
            3 => Ok(Self::Ir),
            other => Err(DomainError::UnknownStemGroup(other)),
        }
    }

    pub const fn regular_category(self) -> VerbCategory {
        match self {
            Self::Ar => VerbCategory::RegularAr,
            Self::Er => VerbCategory::RegularEr,
            Self::Ir => VerbCategory::RegularIr,
        }
    }
}

/// Language-specific tense and mood combinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TenseMood {
    PtPresenteIndicativo,
    PtPreteritoPerfeitoSimples,
    PtPreteritoImperfeito,
    PtImperativoAfirmativo,
    PtFuturoIndicativo,
    EsPresenteIndicativo,
    EsEstarGerundio,
    EsPreteritoPerfectoCompuesto,
    EsPreteritoIndefinido,
    EsPreteritoImperfecto,
    EsFuturoSimple,
    EsImperativoAfirmativo,
}

impl TenseMood {
    pub const PORTUGUESE_A1_A2: &'static [Self] = &[
        Self::PtPresenteIndicativo,
        Self::PtPreteritoPerfeitoSimples,
        Self::PtPreteritoImperfeito,
        Self::PtImperativoAfirmativo,
        Self::PtFuturoIndicativo,
    ];

    pub const SPANISH_A1_A2: &'static [Self] = &[
        Self::EsPresenteIndicativo,
        Self::EsEstarGerundio,
        Self::EsPreteritoPerfectoCompuesto,
        Self::EsPreteritoIndefinido,
        Self::EsPreteritoImperfecto,
        Self::EsFuturoSimple,
        Self::EsImperativoAfirmativo,
    ];

    pub const fn id(self) -> i64 {
        match self {
            Self::PtPresenteIndicativo => 1,
            Self::PtPreteritoPerfeitoSimples => 2,
            Self::PtPreteritoImperfeito => 3,
            Self::PtImperativoAfirmativo => 4,
            Self::PtFuturoIndicativo => 5,
            Self::EsPresenteIndicativo => 101,
            Self::EsEstarGerundio => 102,
            Self::EsPreteritoPerfectoCompuesto => 103,
            Self::EsPreteritoIndefinido => 104,
            Self::EsPreteritoImperfecto => 105,
            Self::EsFuturoSimple => 106,
            Self::EsImperativoAfirmativo => 107,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::PtPresenteIndicativo),
            2 => Ok(Self::PtPreteritoPerfeitoSimples),
            3 => Ok(Self::PtPreteritoImperfeito),
            4 => Ok(Self::PtImperativoAfirmativo),
            5 => Ok(Self::PtFuturoIndicativo),
            101 => Ok(Self::EsPresenteIndicativo),
            102 => Ok(Self::EsEstarGerundio),
            103 => Ok(Self::EsPreteritoPerfectoCompuesto),
            104 => Ok(Self::EsPreteritoIndefinido),
            105 => Ok(Self::EsPreteritoImperfecto),
            106 => Ok(Self::EsFuturoSimple),
            107 => Ok(Self::EsImperativoAfirmativo),
            other => Err(DomainError::UnknownTenseMood(other)),
        }
    }

    pub const fn language(self) -> Language {
        match self {
            Self::PtPresenteIndicativo
            | Self::PtPreteritoPerfeitoSimples
            | Self::PtPreteritoImperfeito
            | Self::PtImperativoAfirmativo
            | Self::PtFuturoIndicativo => Language::PortuguesePt,
            Self::EsPresenteIndicativo
            | Self::EsEstarGerundio
            | Self::EsPreteritoPerfectoCompuesto
            | Self::EsPreteritoIndefinido
            | Self::EsPreteritoImperfecto
            | Self::EsFuturoSimple
            | Self::EsImperativoAfirmativo => Language::SpanishEs,
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::PtPresenteIndicativo => "Presente do indicativo",
            Self::PtPreteritoPerfeitoSimples => "Pretérito perfeito simples",
            Self::PtPreteritoImperfeito => "Pretérito imperfeito",
            Self::PtImperativoAfirmativo => "Imperativo afirmativo",
            Self::PtFuturoIndicativo => "Futuro do indicativo",
            Self::EsPresenteIndicativo => "Presente de indicativo",
            Self::EsEstarGerundio => "Estar + gerundio",
            Self::EsPreteritoPerfectoCompuesto => "Pretérito perfecto compuesto",
            Self::EsPreteritoIndefinido => "Pretérito indefinido",
            Self::EsPreteritoImperfecto => "Pretérito imperfecto",
            Self::EsFuturoSimple => "Futuro simple",
            Self::EsImperativoAfirmativo => "Imperativo afirmativo",
        }
    }

    pub const fn api_key(self) -> &'static str {
        match self {
            Self::PtPresenteIndicativo => "pt_presente_indicativo",
            Self::PtPreteritoPerfeitoSimples => "pt_preterito_perfeito_simples",
            Self::PtPreteritoImperfeito => "pt_preterito_imperfeito",
            Self::PtImperativoAfirmativo => "pt_imperativo_afirmativo",
            Self::PtFuturoIndicativo => "pt_futuro_indicativo",
            Self::EsPresenteIndicativo => "es_presente_indicativo",
            Self::EsEstarGerundio => "es_estar_gerundio",
            Self::EsPreteritoPerfectoCompuesto => "es_preterito_perfecto_compuesto",
            Self::EsPreteritoIndefinido => "es_preterito_indefinido",
            Self::EsPreteritoImperfecto => "es_preterito_imperfecto",
            Self::EsFuturoSimple => "es_futuro_simple",
            Self::EsImperativoAfirmativo => "es_imperativo_afirmativo",
        }
    }

    pub const fn is_imperative(self) -> bool {
        matches!(
            self,
            Self::PtImperativoAfirmativo | Self::EsImperativoAfirmativo
        )
    }

    /// Active grammatical person slots for this tense-mood.
    ///
    /// Omits Portuguese `vós`, Spanish `vosotros / vosotras`, and 1st-person
    /// plural in the affirmative imperative.
    pub const fn active_persons(self) -> &'static [PersonNumber] {
        if self.is_imperative() {
            PersonNumber::IMPERATIVE
        } else {
            PersonNumber::STANDARD
        }
    }
}

/// Grammatical person and number slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonNumber {
    FirstSingular,
    SecondSingular,
    ThirdSingular,
    FirstPlural,
    ThirdPlural,
}

/// Pronoun and native grammatical label displayed for a person slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonPrompt {
    pub pronoun: &'static str,
    pub grammatical_label: &'static str,
}

impl PersonNumber {
    pub const STANDARD: &'static [Self] = &[
        Self::FirstSingular,
        Self::SecondSingular,
        Self::ThirdSingular,
        Self::FirstPlural,
        Self::ThirdPlural,
    ];

    pub const IMPERATIVE: &'static [Self] =
        &[Self::SecondSingular, Self::ThirdSingular, Self::ThirdPlural];

    pub const fn id(self) -> i64 {
        match self {
            Self::FirstSingular => 1,
            Self::SecondSingular => 2,
            Self::ThirdSingular => 3,
            Self::FirstPlural => 4,
            Self::ThirdPlural => 5,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::FirstSingular),
            2 => Ok(Self::SecondSingular),
            3 => Ok(Self::ThirdSingular),
            4 => Ok(Self::FirstPlural),
            5 => Ok(Self::ThirdPlural),
            other => Err(DomainError::UnknownPersonNumber(other)),
        }
    }

    pub const fn prompt(self, tense: TenseMood) -> Option<PersonPrompt> {
        match (tense.language(), tense.is_imperative(), self) {
            (Language::PortuguesePt, false, Self::FirstSingular) => Some(PersonPrompt {
                pronoun: "eu",
                grammatical_label: "1.ª pessoa do singular",
            }),
            (Language::PortuguesePt, false, Self::SecondSingular) => Some(PersonPrompt {
                pronoun: "tu",
                grammatical_label: "2.ª pessoa do singular",
            }),
            (Language::PortuguesePt, false, Self::ThirdSingular) => Some(PersonPrompt {
                pronoun: "ele / ela / você",
                grammatical_label: "3.ª pessoa do singular",
            }),
            (Language::PortuguesePt, false, Self::FirstPlural) => Some(PersonPrompt {
                pronoun: "nós",
                grammatical_label: "1.ª pessoa do plural",
            }),
            (Language::PortuguesePt, false, Self::ThirdPlural) => Some(PersonPrompt {
                pronoun: "eles / elas / vocês",
                grammatical_label: "3.ª pessoa do plural",
            }),
            (Language::PortuguesePt, true, Self::SecondSingular) => Some(PersonPrompt {
                pronoun: "tu",
                grammatical_label: "2.ª pessoa do singular",
            }),
            (Language::PortuguesePt, true, Self::ThirdSingular) => Some(PersonPrompt {
                pronoun: "você",
                grammatical_label: "3.ª pessoa do singular",
            }),
            (Language::PortuguesePt, true, Self::ThirdPlural) => Some(PersonPrompt {
                pronoun: "vocês",
                grammatical_label: "3.ª pessoa do plural",
            }),
            (Language::SpanishEs, false, Self::FirstSingular) => Some(PersonPrompt {
                pronoun: "yo",
                grammatical_label: "1.ª persona del singular",
            }),
            (Language::SpanishEs, false, Self::SecondSingular) => Some(PersonPrompt {
                pronoun: "tú",
                grammatical_label: "2.ª persona del singular",
            }),
            (Language::SpanishEs, false, Self::ThirdSingular) => Some(PersonPrompt {
                pronoun: "él / ella / usted",
                grammatical_label: "3.ª persona del singular",
            }),
            (Language::SpanishEs, false, Self::FirstPlural) => Some(PersonPrompt {
                pronoun: "nosotros / nosotras",
                grammatical_label: "1.ª persona del plural",
            }),
            (Language::SpanishEs, false, Self::ThirdPlural) => Some(PersonPrompt {
                pronoun: "ellos / ellas / ustedes",
                grammatical_label: "3.ª persona del plural",
            }),
            (Language::SpanishEs, true, Self::SecondSingular) => Some(PersonPrompt {
                pronoun: "tú",
                grammatical_label: "2.ª persona del singular",
            }),
            (Language::SpanishEs, true, Self::ThirdSingular) => Some(PersonPrompt {
                pronoun: "usted",
                grammatical_label: "3.ª persona del singular",
            }),
            (Language::SpanishEs, true, Self::ThirdPlural) => Some(PersonPrompt {
                pronoun: "ustedes",
                grammatical_label: "3.ª persona del plural",
            }),
            (_, true, Self::FirstSingular | Self::FirstPlural) => None,
        }
    }
}

/// Slot-level regularity category (the five columns of the conjugation matrix).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerbCategory {
    RegularAr,
    RegularEr,
    RegularIr,
    RecurringIrregular,
    NonRecurringIrregular,
}

impl VerbCategory {
    pub const ALL: [Self; 5] = [
        Self::RegularAr,
        Self::RegularEr,
        Self::RegularIr,
        Self::RecurringIrregular,
        Self::NonRecurringIrregular,
    ];

    pub const fn id(self) -> i64 {
        match self {
            Self::RegularAr => 1,
            Self::RegularEr => 2,
            Self::RegularIr => 3,
            Self::RecurringIrregular => 4,
            Self::NonRecurringIrregular => 5,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            1 => Ok(Self::RegularAr),
            2 => Ok(Self::RegularEr),
            3 => Ok(Self::RegularIr),
            4 => Ok(Self::RecurringIrregular),
            5 => Ok(Self::NonRecurringIrregular),
            other => Err(DomainError::UnknownVerbCategory(other)),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::RegularAr => "-ar",
            Self::RegularEr => "-er",
            Self::RegularIr => "-ir",
            Self::RecurringIrregular => "Recurring irregular",
            Self::NonRecurringIrregular => "Non-recurring irregular",
        }
    }

    pub const fn api_key(self) -> &'static str {
        match self {
            Self::RegularAr => "regular_ar",
            Self::RegularEr => "regular_er",
            Self::RegularIr => "regular_ir",
            Self::RecurringIrregular => "recurring_irregular",
            Self::NonRecurringIrregular => "non_recurring_irregular",
        }
    }
}

/// Quiz question presentation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionMode {
    WithoutContext,
    WithContext,
}

impl QuestionMode {
    pub const fn id(self) -> i64 {
        match self {
            Self::WithoutContext => 0,
            Self::WithContext => 1,
        }
    }

    pub fn from_id(id: i64) -> Result<Self, DomainError> {
        match id {
            0 => Ok(Self::WithoutContext),
            1 => Ok(Self::WithContext),
            other => Err(DomainError::UnknownQuestionMode(other)),
        }
    }
}

/// Validated verb infinitive (lowercase Unicode letters plus optional Portuguese `-se` hyphen).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Infinitive(String);

impl Infinitive {
    pub fn new(raw: &str) -> Result<Self, DomainError> {
        if raw.is_empty() {
            return Err(DomainError::InvalidInfinitive("must not be empty".into()));
        }
        if raw != raw.trim() {
            return Err(DomainError::InvalidInfinitive(format!(
                "must not have leading or trailing whitespace: {raw:?}"
            )));
        }
        if raw.to_lowercase() != raw {
            return Err(DomainError::InvalidInfinitive(format!(
                "must be lowercase: {raw:?}"
            )));
        }
        if raw.chars().any(|c| !(c.is_alphabetic() || c == '-')) {
            return Err(DomainError::InvalidInfinitive(format!(
                "contains invalid character: {raw:?}"
            )));
        }
        if raw.starts_with('-') || raw.ends_with('-') || raw.contains("--") {
            return Err(DomainError::InvalidInfinitive(format!(
                "invalid hyphen placement: {raw:?}"
            )));
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Infinitive {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(&raw).map_err(serde::de::Error::custom)
    }
}

/// Validated canonical conjugated form (non-empty, trimmed, no control chars, single spaces).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct ConjugatedForm(String);

impl ConjugatedForm {
    pub fn new(raw: &str) -> Result<Self, DomainError> {
        if raw.is_empty() {
            return Err(DomainError::InvalidConjugatedForm(
                "must not be empty".into(),
            ));
        }
        if raw != raw.trim() {
            return Err(DomainError::InvalidConjugatedForm(format!(
                "must not have leading or trailing whitespace: {raw:?}"
            )));
        }
        if raw.contains("  ") {
            return Err(DomainError::InvalidConjugatedForm(format!(
                "must not contain consecutive spaces: {raw:?}"
            )));
        }
        if raw
            .chars()
            .any(|c| c.is_control() || (c.is_whitespace() && c != ' '))
        {
            return Err(DomainError::InvalidConjugatedForm(format!(
                "contains invalid whitespace or control character: {raw:?}"
            )));
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for ConjugatedForm {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::new(&raw).map_err(serde::de::Error::custom)
    }
}

macro_rules! define_positive_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(i64);

        impl $name {
            pub fn new(value: i64) -> Result<Self, DomainError> {
                if value <= 0 {
                    return Err(DomainError::NonPositiveId(value));
                }
                Ok(Self(value))
            }

            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = i64::deserialize(deserializer)?;
                Self::new(value).map_err(serde::de::Error::custom)
            }
        }
    };
}

define_positive_id!(VerbId);
define_positive_id!(ConjugationId);
define_positive_id!(QuestionId);

/// Deterministic random seed for question selection.
///
/// Serializes as a decimal string in JSON so JavaScript browser clients never
/// lose precision on 64-bit values above `Number.MAX_SAFE_INTEGER` (2^53 - 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl Serialize for Seed {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SeedVisitor;

        impl serde::de::Visitor<'_> for SeedVisitor {
            type Value = Seed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a 64-bit unsigned integer or decimal string")
            }

            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(Seed::from_u64(value))
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                value
                    .parse::<u64>()
                    .map(Seed::from_u64)
                    .map_err(|_| E::custom(format!("invalid u64 seed string: {value:?}")))
            }
        }

        deserializer.deserialize_any(SeedVisitor)
    }
}

impl Seed {
    pub const fn from_u64(value: u64) -> Self {
        Self(value)
    }

    /// Parses an integer string directly, or derives a deterministic 64-bit
    /// seed via SHA-256 from any non-empty trimmed string. Returns `None` for
    /// empty or whitespace-only input.
    pub fn parse_optional(input: &str) -> Option<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Ok(value) = trimmed.parse::<u64>() {
            return Some(Self::from_u64(value));
        }
        let digest = Sha256::digest(trimmed.as_bytes());
        let bytes: [u8; 8] = [
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ];
        Some(Self::from_u64(u64::from_le_bytes(bytes)))
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Allowed preset session lengths (`20`, `50`, or `100` questions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SessionLength {
    Short = 20,
    Medium = 50,
    Long = 100,
}

impl SessionLength {
    pub const ALL: [Self; 3] = [Self::Short, Self::Medium, Self::Long];

    pub const fn count(self) -> usize {
        self as usize
    }

    pub fn from_count(count: usize) -> Result<Self, DomainError> {
        match count {
            20 => Ok(Self::Short),
            50 => Ok(Self::Medium),
            100 => Ok(Self::Long),
            other => Err(DomainError::InvalidSessionLength(other)),
        }
    }
}

impl Serialize for SessionLength {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.count() as u64)
    }
}

impl<'de> Deserialize<'de> for SessionLength {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let count = usize::deserialize(deserializer)?;
        Self::from_count(count).map_err(serde::de::Error::custom)
    }
}

/// A single entry in the conjugation matrix (`tense_mood` x `verb_category`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CategoryCell {
    pub tense: TenseMood,
    pub category: VerbCategory,
}

/// Validated non-empty set of `(TenseMood, VerbCategory)` matrix entries for a
/// specific [`Language`], encoded compactly as a canonical 64-bit mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CategorySelection {
    language: Language,
    mask: u64,
}

impl CategorySelection {
    fn valid_mask_for(language: Language) -> u64 {
        let total_bits = language.tenses().len() * VerbCategory::ALL.len();
        debug_assert!(total_bits < 64);
        (1u64 << total_bits) - 1
    }

    fn bit_index(language: Language, tense: TenseMood, category: VerbCategory) -> Option<u32> {
        let row = language.tenses().iter().position(|&t| t == tense)?;
        let col = VerbCategory::ALL.iter().position(|&c| c == category)?;
        Some((row * VerbCategory::ALL.len() + col) as u32)
    }

    /// Constructs a validated selection from explicit `(TenseMood, VerbCategory)`
    /// matrix entries, rejecting empty selections and tense-language mismatches.
    pub fn new(language: Language, cells: &[CategoryCell]) -> Result<Self, DomainError> {
        let mut mask = 0u64;
        for cell in cells {
            let bit = Self::bit_index(language, cell.tense, cell.category).ok_or(
                DomainError::TenseLanguageMismatch {
                    language,
                    tense: cell.tense,
                },
            )?;
            mask |= 1u64 << bit;
        }
        if mask == 0 {
            return Err(DomainError::EmptyCategorySelection);
        }
        Ok(Self { language, mask })
    }

    /// Constructs a selection containing every tense-mood and verb-category
    /// entry for `language`.
    pub fn all_for(language: Language) -> Self {
        Self {
            language,
            mask: Self::valid_mask_for(language),
        }
    }

    /// Constructs a validated selection from a canonical 64-bit bitmask.
    pub fn from_mask(language: Language, mask: u64) -> Result<Self, DomainError> {
        if mask == 0 {
            return Err(DomainError::EmptyCategorySelection);
        }
        let allowed = Self::valid_mask_for(language);
        if (mask & !allowed) != 0 {
            return Err(DomainError::InvalidCategoryMask { language, mask });
        }
        Ok(Self { language, mask })
    }

    pub const fn language(&self) -> Language {
        self.language
    }

    pub const fn mask(&self) -> u64 {
        self.mask
    }

    pub fn contains(&self, tense: TenseMood, category: VerbCategory) -> bool {
        Self::bit_index(self.language, tense, category)
            .is_some_and(|bit| (self.mask & (1u64 << bit)) != 0)
    }

    pub fn cells(&self) -> Vec<CategoryCell> {
        let mut out = Vec::new();
        for &tense in self.language.tenses() {
            for &category in &VerbCategory::ALL {
                if self.contains(tense, category) {
                    out.push(CategoryCell { tense, category });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imperative_omits_first_person_singular_and_plural() {
        assert_eq!(
            TenseMood::PtImperativoAfirmativo.active_persons(),
            &[
                PersonNumber::SecondSingular,
                PersonNumber::ThirdSingular,
                PersonNumber::ThirdPlural,
            ]
        );
        assert_eq!(
            TenseMood::EsImperativoAfirmativo.active_persons(),
            &[
                PersonNumber::SecondSingular,
                PersonNumber::ThirdSingular,
                PersonNumber::ThirdPlural,
            ]
        );
        assert!(
            PersonNumber::FirstSingular
                .prompt(TenseMood::PtImperativoAfirmativo)
                .is_none()
        );
        assert!(
            PersonNumber::FirstPlural
                .prompt(TenseMood::PtImperativoAfirmativo)
                .is_none()
        );
        assert!(
            PersonNumber::FirstPlural
                .prompt(TenseMood::EsImperativoAfirmativo)
                .is_none()
        );
    }

    #[test]
    fn prompts_never_include_vos_or_vosotros() {
        for &lang in &Language::ALL {
            for &tense in lang.tenses() {
                for &person in tense.active_persons() {
                    let prompt = person.prompt(tense).expect("active slot must have prompt");
                    assert!(!prompt.pronoun.contains("vós"));
                    assert!(!prompt.pronoun.contains("vosotros"));
                    assert!(!prompt.pronoun.contains("vosotras"));
                }
            }
        }
    }

    #[test]
    fn cefr_ceiling_is_cumulative() {
        assert!(CefrLevel::A1.is_within(CefrLevel::A1));
        assert!(!CefrLevel::A2.is_within(CefrLevel::A1));
        assert!(CefrLevel::A1.is_within(CefrLevel::A2));
        assert!(CefrLevel::A2.is_within(CefrLevel::A2));
    }

    #[test]
    fn infinitive_rejects_invalid_values_and_deserialization() {
        assert!(Infinitive::new("falar").is_ok());
        assert!(Infinitive::new("levantar-se").is_ok());
        assert!(Infinitive::new("pôr").is_ok());
        assert!(Infinitive::new("").is_err());
        assert!(Infinitive::new("Falar").is_err());
        assert!(Infinitive::new(" falar").is_err());
        assert!(Infinitive::new("falar com").is_err());
        assert!(Infinitive::new("-falar").is_err());
        assert!(serde_json::from_str::<Infinitive>("\"Falar\"").is_err());
    }

    #[test]
    fn conjugated_form_validates_invariants() {
        assert!(ConjugatedForm::new("falámos").is_ok());
        assert!(ConjugatedForm::new("estoy hablando").is_ok());
        assert!(ConjugatedForm::new("levanto-me").is_ok());
        assert!(ConjugatedForm::new("").is_err());
        assert!(ConjugatedForm::new(" falámos").is_err());
        assert!(ConjugatedForm::new("estoy  hablando").is_err());
        assert!(ConjugatedForm::new("estoy\thablando").is_err());
        assert!(serde_json::from_str::<ConjugatedForm>("\"\"").is_err());
    }

    #[test]
    fn positive_ids_reject_zero_and_negative() {
        assert!(VerbId::new(0).is_err());
        assert!(VerbId::new(-5).is_err());
        assert_eq!(VerbId::new(7).unwrap().get(), 7);
        assert!(serde_json::from_str::<QuestionId>("0").is_err());
    }

    #[test]
    fn seed_parsing_is_deterministic() {
        assert_eq!(Seed::parse_optional(""), None);
        assert_eq!(Seed::parse_optional("   "), None);
        assert_eq!(Seed::parse_optional("42"), Some(Seed::from_u64(42)));
        assert_eq!(
            Seed::parse_optional("lisboa"),
            Seed::parse_optional("  lisboa  ")
        );
        assert_ne!(
            Seed::parse_optional("lisboa"),
            Seed::parse_optional("madrid")
        );

        // Seeds above JS Number.MAX_SAFE_INTEGER (2^53 - 1) serialize as exact
        // decimal strings and deserialize losslessly back to the identical u64.
        let large = Seed::from_u64(9_007_199_254_740_993);
        let serialized = serde_json::to_string(&large).unwrap();
        assert_eq!(serialized, "\"9007199254740993\"");
        assert_eq!(serde_json::from_str::<Seed>(&serialized).unwrap(), large);
        assert_eq!(
            serde_json::from_str::<Seed>("42").unwrap(),
            Seed::from_u64(42)
        );
        assert!(serde_json::from_str::<Seed>("\"not-a-number\"").is_err());
    }

    #[test]
    fn session_length_accepts_only_presets() {
        assert_eq!(SessionLength::from_count(20), Ok(SessionLength::Short));
        assert_eq!(SessionLength::from_count(50), Ok(SessionLength::Medium));
        assert_eq!(SessionLength::from_count(100), Ok(SessionLength::Long));
        assert!(SessionLength::from_count(10).is_err());
        assert!(serde_json::from_str::<SessionLength>("20").is_ok());
        assert!(serde_json::from_str::<SessionLength>("25").is_err());
        assert_eq!(serde_json::to_string(&SessionLength::Medium).unwrap(), "50");
    }

    #[test]
    fn category_selection_validates_language_and_mask_roundtrip() {
        assert!(CategorySelection::new(Language::PortuguesePt, &[]).is_err());
        assert!(
            CategorySelection::new(
                Language::PortuguesePt,
                &[CategoryCell {
                    tense: TenseMood::EsPresenteIndicativo,
                    category: VerbCategory::RegularAr,
                }],
            )
            .is_err()
        );
        assert!(CategorySelection::from_mask(Language::PortuguesePt, 0).is_err());
        assert!(CategorySelection::from_mask(Language::PortuguesePt, 1u64 << 60).is_err());

        let sel = CategorySelection::new(
            Language::PortuguesePt,
            &[
                CategoryCell {
                    tense: TenseMood::PtPreteritoPerfeitoSimples,
                    category: VerbCategory::RecurringIrregular,
                },
                CategoryCell {
                    tense: TenseMood::PtPresenteIndicativo,
                    category: VerbCategory::RegularAr,
                },
            ],
        )
        .unwrap();
        let roundtrip = CategorySelection::from_mask(Language::PortuguesePt, sel.mask()).unwrap();
        assert_eq!(sel, roundtrip);
        assert!(sel.contains(
            TenseMood::PtPreteritoPerfeitoSimples,
            VerbCategory::RecurringIrregular
        ));
        assert!(!sel.contains(
            TenseMood::PtPreteritoPerfeitoSimples,
            VerbCategory::RegularAr
        ));
    }

    #[test]
    fn api_keys_match_serde_serialization() {
        for &lang in &Language::ALL {
            assert_eq!(serde_json::to_value(lang).unwrap(), lang.api_key());
            for &tense in lang.tenses() {
                assert_eq!(serde_json::to_value(tense).unwrap(), tense.api_key());
            }
        }
        for &cat in &VerbCategory::ALL {
            assert_eq!(serde_json::to_value(cat).unwrap(), cat.api_key());
        }
    }
}
