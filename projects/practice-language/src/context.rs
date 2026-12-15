pub mod vocab;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::context::vocab::CefrVocab;
use crate::domain::{
    CefrLevel, ConjugatedForm, Infinitive, Language, PersonNumber, TenseMood, VerbCategory,
};
use crate::morphology::GeneratedVerb;

/// Raw specification of a single with-context fill-in-the-blank question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextQuestionSpec {
    pub language: Language,
    pub infinitive: Infinitive,
    pub tense: TenseMood,
    pub person: PersonNumber,
    pub cefr_level: CefrLevel,
    pub sentence_before: String,
    pub sentence_after: String,
    pub answer_override: Option<ConjugatedForm>,
}

/// A with-context question that passed all four verification stages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedContextQuestion {
    pub language: Language,
    pub infinitive: Infinitive,
    pub tense: TenseMood,
    pub person: PersonNumber,
    pub category: VerbCategory,
    pub cefr_level: CefrLevel,
    pub sentence_before: String,
    pub sentence_after: String,
    pub answer_override: Option<ConjugatedForm>,
    pub expected_answer: ConjugatedForm,
}

/// Failures raised by the four-stage with-context verification pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ContextVerificationError {
    #[error("tense {tense:?} does not belong to language {language:?}")]
    TenseLanguageMismatch {
        language: Language,
        tense: TenseMood,
    },
    #[error(
        "target conjugation not found in ground truth: {language:?} {infinitive} {tense:?} {person:?}"
    )]
    UnknownConjugation {
        language: Language,
        infinitive: String,
        tense: TenseMood,
        person: PersonNumber,
    },
    #[error(
        "verb {infinitive} is {verb_level:?}, exceeding question CEFR level {question_level:?}"
    )]
    VerbExceedsQuestionCefr {
        infinitive: String,
        verb_level: CefrLevel,
        question_level: CefrLevel,
    },
    #[error("malformed sentence: {0}")]
    MalformedSentence(String),
    #[error("mesoclisis is forbidden: {0}")]
    MesoclisisForbidden(String),
    #[error("unexpected answer_override `{0}` for a non-proclisis context")]
    UnexpectedAnswerOverride(String),
    #[error("European Portuguese proclisis trigger requires answer_override `{expected}`")]
    MissingProclisisOverride { expected: String },
    #[error("answer_override `{found}` does not match expected proclitic form `{expected}`")]
    MismatchedProclisisOverride { expected: String, found: String },
    #[error("regional dialect violation: disallowed marker `{marker}`")]
    DialectViolation { marker: String },
    #[error("word `{word}` exceeds question CEFR level {max_level:?}")]
    VocabularyCeilingExceeded { word: String, max_level: CefrLevel },
    #[error("sentence lacks an unambiguous temporal/syntactic cue for {tense:?}")]
    MissingTenseCue { tense: TenseMood },
    #[error("sentence contains a conflicting temporal cue `{cue}` for {tense:?}")]
    ConflictingTenseCue { tense: TenseMood, cue: String },
    #[error("sentence lacks an unambiguous subject/vocative cue for {person:?}")]
    MissingPersonCue { person: PersonNumber },
    #[error("sentence contains a conflicting subject/vocative cue `{cue}` for {person:?}")]
    ConflictingPersonCue { person: PersonNumber, cue: String },
    #[error("duplicate context sentence for {infinitive} {tense:?} {person:?}")]
    DuplicateQuestion {
        infinitive: String,
        tense: TenseMood,
        person: PersonNumber,
    },
}

struct GroundTruthEntry {
    verb_cefr: CefrLevel,
    is_reflexive: bool,
    category: VerbCategory,
    canonical_form: ConjugatedForm,
}

/// Four-stage automated verifier for with-context fill-in-the-blank questions.
pub struct ContextVerifier {
    ground_truth: HashMap<(Language, String, TenseMood, PersonNumber), GroundTruthEntry>,
    pt_vocab: CefrVocab,
    es_vocab: CefrVocab,
}

impl ContextVerifier {
    pub fn new(verbs: &[GeneratedVerb]) -> Self {
        let mut ground_truth = HashMap::new();
        for verb in verbs {
            for conj in &verb.conjugations {
                ground_truth.insert(
                    (
                        verb.language,
                        verb.infinitive.as_str().to_owned(),
                        conj.tense,
                        conj.person,
                    ),
                    GroundTruthEntry {
                        verb_cefr: verb.cefr_level,
                        is_reflexive: verb.is_reflexive,
                        category: conj.category,
                        canonical_form: conj.form.clone(),
                    },
                );
            }
        }
        Self {
            ground_truth,
            pt_vocab: CefrVocab::build(Language::PortuguesePt, verbs),
            es_vocab: CefrVocab::build(Language::SpanishEs, verbs),
        }
    }

    /// Verifies a single with-context question across all four pipeline stages.
    pub fn verify_one(
        &self,
        spec: &ContextQuestionSpec,
    ) -> Result<VerifiedContextQuestion, ContextVerificationError> {
        // Stage 1: Ground truth, sentence shape, mesoclisis, and proclisis rules.
        if spec.tense.language() != spec.language {
            return Err(ContextVerificationError::TenseLanguageMismatch {
                language: spec.language,
                tense: spec.tense,
            });
        }
        if let Some(ovr) = &spec.answer_override
            && looks_like_mesoclisis(ovr.as_str())
        {
            return Err(ContextVerificationError::MesoclisisForbidden(
                ovr.as_str().to_owned(),
            ));
        }

        let key = (
            spec.language,
            spec.infinitive.as_str().to_owned(),
            spec.tense,
            spec.person,
        );
        let entry = self.ground_truth.get(&key).ok_or_else(|| {
            ContextVerificationError::UnknownConjugation {
                language: spec.language,
                infinitive: spec.infinitive.as_str().to_owned(),
                tense: spec.tense,
                person: spec.person,
            }
        })?;

        if !entry.verb_cefr.is_within(spec.cefr_level) {
            return Err(ContextVerificationError::VerbExceedsQuestionCefr {
                infinitive: spec.infinitive.as_str().to_owned(),
                verb_level: entry.verb_cefr,
                question_level: spec.cefr_level,
            });
        }

        validate_sentence_shape(&spec.sentence_before, &spec.sentence_after)?;

        let expected_answer = verify_proclisis_and_answer(spec, entry)?;

        // Stage 2: Regional dialect filter (reject Brazilian PT / Latin American ES markers).
        check_regional_dialect(spec.language, &spec.sentence_before, &spec.sentence_after)?;

        // Stage 3: CEFR vocabulary ceiling check on every non-target word.
        let vocab = match spec.language {
            Language::PortuguesePt => &self.pt_vocab,
            Language::SpanishEs => &self.es_vocab,
        };
        check_vocabulary_ceiling(
            vocab,
            spec.cefr_level,
            &spec.sentence_before,
            &spec.sentence_after,
        )?;

        // Stage 4: Unambiguity check (explicit temporal/syntactic tense cue + person cue).
        check_tense_and_person_cues(spec, entry.is_reflexive)?;

        Ok(VerifiedContextQuestion {
            language: spec.language,
            infinitive: spec.infinitive.clone(),
            tense: spec.tense,
            person: spec.person,
            category: entry.category,
            cefr_level: spec.cefr_level,
            sentence_before: spec.sentence_before.clone(),
            sentence_after: spec.sentence_after.clone(),
            answer_override: spec.answer_override.clone(),
            expected_answer,
        })
    }

    /// Verifies an entire batch of with-context questions, also rejecting duplicates.
    pub fn verify_all(
        &self,
        specs: &[ContextQuestionSpec],
    ) -> Result<Vec<VerifiedContextQuestion>, ContextVerificationError> {
        let mut seen = HashSet::with_capacity(specs.len());
        let mut out = Vec::with_capacity(specs.len());
        for spec in specs {
            let verified = self.verify_one(spec)?;
            let dedup_key = (
                spec.language,
                spec.infinitive.as_str().to_owned(),
                spec.tense,
                spec.person,
                spec.sentence_before.clone(),
                spec.sentence_after.clone(),
            );
            if !seen.insert(dedup_key) {
                return Err(ContextVerificationError::DuplicateQuestion {
                    infinitive: spec.infinitive.as_str().to_owned(),
                    tense: spec.tense,
                    person: spec.person,
                });
            }
            out.push(verified);
        }
        Ok(out)
    }
}

/// Parses and verifies a JSON string of with-context question specifications
/// against `verbs`.
pub fn load_context_questions_from_str(
    raw_json: &str,
    verbs: &[GeneratedVerb],
) -> Result<Vec<VerifiedContextQuestion>, String> {
    let specs: Vec<ContextQuestionSpec> =
        serde_json::from_str(raw_json).map_err(|e| format!("failed to parse context JSON: {e}"))?;
    let verifier = ContextVerifier::new(verbs);
    verifier
        .verify_all(&specs)
        .map_err(|e| format!("context dataset verification failed: {e}"))
}

/// Reads, parses, and verifies an external JSON file of with-context question
/// specifications against `verbs`.
pub fn load_context_questions_from_file(
    path: &Path,
    verbs: &[GeneratedVerb],
) -> Result<Vec<VerifiedContextQuestion>, String> {
    let raw =
        fs::read_to_string(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    load_context_questions_from_str(&raw, verbs)
}

fn looks_like_mesoclisis(form: &str) -> bool {
    ["-me-", "-te-", "-se-", "-nos-"]
        .iter()
        .any(|pat| form.contains(pat))
}

fn validate_sentence_shape(before: &str, after: &str) -> Result<(), ContextVerificationError> {
    if before.trim().is_empty() && after.trim().is_empty() {
        return Err(ContextVerificationError::MalformedSentence(
            "sentence has no context around the blank".into(),
        ));
    }
    if before.contains("___") || after.contains("___") {
        return Err(ContextVerificationError::MalformedSentence(
            "blank placeholder `___` must not appear inside sentence_before or sentence_after"
                .into(),
        ));
    }
    if !before.is_empty()
        && !before.ends_with(' ')
        && !before.ends_with('¡')
        && !before.ends_with('¿')
    {
        return Err(ContextVerificationError::MalformedSentence(format!(
            "sentence_before must end with a space or opening punctuation: {before:?}"
        )));
    }
    let after_trimmed = after.trim_end();
    if !matches!(after_trimmed.chars().last(), Some('.' | '?' | '!')) {
        return Err(ContextVerificationError::MalformedSentence(format!(
            "sentence_after must end with terminal punctuation (. ? !): {after:?}"
        )));
    }
    if !after.is_empty()
        && !after.starts_with(' ')
        && !after.starts_with('.')
        && !after.starts_with(',')
        && !after.starts_with('?')
        && !after.starts_with('!')
    {
        return Err(ContextVerificationError::MalformedSentence(format!(
            "sentence_after must begin with a space or punctuation: {after:?}"
        )));
    }
    Ok(())
}

/// Derives the European Portuguese proclitic form from a canonical enclitic form
/// (for example, `levanto-me` -> `me levanto`; `levantamo-nos` -> `nos levantamos`).
pub fn derive_pt_proclitic(enclitic: &str) -> Option<String> {
    let (verb_part, clitic) = enclitic.rsplit_once('-')?;
    if clitic == "nos" {
        Some(format!("nos {verb_part}s"))
    } else {
        Some(format!("{clitic} {verb_part}"))
    }
}

/// Checks whether the active clause immediately preceding the blank contains a
/// European Portuguese proclisis trigger (excluding temporal phrases like
/// `todos os dias`).
fn pt_clause_triggers_proclisis(sentence_before: &str) -> bool {
    let clause = sentence_before
        .rsplit([',', ';', ':'])
        .next()
        .unwrap_or(sentence_before);
    let tokens: Vec<String> = tokenize(clause);
    for (idx, tok) in tokens.iter().enumerate() {
        if matches!(
            tok.as_str(),
            "não"
                | "nunca"
                | "jamais"
                | "já"
                | "também"
                | "ainda"
                | "só"
                | "apenas"
                | "ninguém"
                | "nada"
                | "quem"
                | "onde"
                | "que"
                | "porque"
                | "embora"
                | "sempre"
        ) {
            return true;
        }
        if tok == "todos" {
            let next = tokens.get(idx + 1).map(String::as_str);
            if !matches!(next, Some("os" | "as")) {
                return true;
            }
        }
    }
    false
}

fn verify_proclisis_and_answer(
    spec: &ContextQuestionSpec,
    entry: &GroundTruthEntry,
) -> Result<ConjugatedForm, ContextVerificationError> {
    if spec.language == Language::PortuguesePt && entry.is_reflexive && !spec.tense.is_imperative()
    {
        let triggers_proclisis = pt_clause_triggers_proclisis(&spec.sentence_before);
        let expected_proclitic =
            derive_pt_proclitic(entry.canonical_form.as_str()).ok_or_else(|| {
                ContextVerificationError::MalformedSentence(format!(
                    "expected enclitic hyphen in {}",
                    entry.canonical_form.as_str()
                ))
            })?;
        if triggers_proclisis {
            match &spec.answer_override {
                None => {
                    return Err(ContextVerificationError::MissingProclisisOverride {
                        expected: expected_proclitic,
                    });
                },
                Some(ovr) if ovr.as_str() != expected_proclitic => {
                    return Err(ContextVerificationError::MismatchedProclisisOverride {
                        expected: expected_proclitic,
                        found: ovr.as_str().to_owned(),
                    });
                },
                Some(ovr) => return Ok(ovr.clone()),
            }
        }
    }

    if let Some(ovr) = &spec.answer_override {
        return Err(ContextVerificationError::UnexpectedAnswerOverride(
            ovr.as_str().to_owned(),
        ));
    }

    Ok(entry.canonical_form.clone())
}

const BR_PORTUGUESE_MARKERS: &[&str] = &[
    "ônibus",
    "trem",
    "celular",
    "sorvete",
    "geladeira",
    "banheiro",
    "xícara",
    "suco",
    "abacaxi",
    "caminhão",
    "esporte",
    "macarrão",
    "tô",
    "tá",
    "pra",
    "pro",
    "cadê",
    "moleque",
    "legal",
];

const LATAM_SPANISH_MARKERS: &[&str] = &[
    "computadora",
    "celular",
    "carro",
    "manejar",
    "platicar",
    "camión",
    "boleto",
    "mesero",
    "mesera",
    "jugo",
    "palta",
    "frijoles",
    "estacionamiento",
    "departamento",
    "chamarra",
    "lentes",
    "recámara",
    "alberca",
    "banqueta",
    "vos",
    "tenés",
    "podés",
    "sos",
    "hablás",
    "comés",
    "vivís",
];

fn check_regional_dialect(
    language: Language,
    before: &str,
    after: &str,
) -> Result<(), ContextVerificationError> {
    let combined = format!("{before} {after}");
    let tokens = tokenize(&combined);
    let lowered = combined.to_lowercase();

    match language {
        Language::PortuguesePt => {
            if lowered.contains("café da manhã") {
                return Err(ContextVerificationError::DialectViolation {
                    marker: "café da manhã".into(),
                });
            }
            for tok in &tokens {
                if BR_PORTUGUESE_MARKERS.contains(&tok.as_str()) {
                    return Err(ContextVerificationError::DialectViolation {
                        marker: tok.clone(),
                    });
                }
            }
            // Reject Brazilian `estar + gerúndio` progressive (`estou falando`).
            for pair in tokens.windows(2) {
                if matches!(
                    pair[0].as_str(),
                    "estou" | "estás" | "está" | "estamos" | "estão"
                ) && (pair[1].ends_with("ando")
                    || pair[1].ends_with("endo")
                    || pair[1].ends_with("indo"))
                {
                    return Err(ContextVerificationError::DialectViolation {
                        marker: format!("{} {}", pair[0], pair[1]),
                    });
                }
            }
        },
        Language::SpanishEs => {
            for tok in &tokens {
                if LATAM_SPANISH_MARKERS.contains(&tok.as_str()) {
                    return Err(ContextVerificationError::DialectViolation {
                        marker: tok.clone(),
                    });
                }
            }
        },
    }
    Ok(())
}

fn check_vocabulary_ceiling(
    vocab: &CefrVocab,
    max_level: CefrLevel,
    before: &str,
    after: &str,
) -> Result<(), ContextVerificationError> {
    for tok in tokenize(before).into_iter().chain(tokenize(after)) {
        if !vocab.allows(&tok, max_level) {
            return Err(ContextVerificationError::VocabularyCeilingExceeded {
                word: tok,
                max_level,
            });
        }
    }
    Ok(())
}

fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphabetic() || c.is_ascii_digit() || c == '-'))
        .map(|s| s.trim_matches('-').to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn check_tense_and_person_cues(
    spec: &ContextQuestionSpec,
    _is_reflexive: bool,
) -> Result<(), ContextVerificationError> {
    let full_lower = format!("{} {}", spec.sentence_before, spec.sentence_after).to_lowercase();
    let tokens = tokenize(&full_lower);

    if let Some(conflict) = find_conflicting_tense_cue(spec.tense, &tokens) {
        return Err(ContextVerificationError::ConflictingTenseCue {
            tense: spec.tense,
            cue: conflict.to_owned(),
        });
    }

    let has_tense_cue = match spec.tense {
        TenseMood::PtPresenteIndicativo => contains_any_token_phrase(
            &tokens,
            &[
                &["todos", "os", "dias"],
                &["todas", "as", "manhãs"],
                &["todas", "as", "tardes"],
                &["todas", "as", "noites"],
                &["todas", "as", "semanas"],
                &["sempre"],
                &["normalmente"],
                &["geralmente"],
                &["nunca"],
                &["agora"],
                &["hoje", "em", "dia"],
                &["ainda", "hoje"],
                &["frequentemente"],
                &["muitas", "vezes"],
                &["às", "vezes"],
                &["aos", "sábados"],
                &["aos", "domingos"],
                &["neste", "momento"],
                &["cada", "dia"],
                &["de", "manhã"],
                &["todos", "os", "anos"],
                &["em", "portugal"],
                &["no", "inverno"],
                &["no", "verão"],
            ],
        ),
        TenseMood::PtPreteritoPerfeitoSimples => {
            contains_any_token_phrase(&tokens, PT_COMPLETED_PAST_CUES)
                || contains_any_token_phrase(&tokens, &[&["esta", "manhã"]])
        },
        TenseMood::PtPreteritoImperfeito => {
            full_lower.contains("antes,")
                || contains_any_token_phrase(&tokens, PT_HABITUAL_PAST_CUES)
                || contains_any_token_phrase(
                    &tokens,
                    &[
                        &["todos", "os", "verões"],
                        &["todos", "os", "invernos"],
                        &["enquanto"],
                    ],
                )
        },
        TenseMood::PtFuturoIndicativo => {
            has_standalone_portuguese_tomorrow(&tokens)
                || contains_any_token_phrase(&tokens, PT_FUTURE_ONLY_PHRASES)
                || contains_any_token_phrase(
                    &tokens,
                    &[
                        &["em", "breve"],
                        &["brevemente"],
                        &["daqui", "a"],
                        &["onde"],
                        &["quem"],
                        &["que", "horas"],
                        &["quantos"],
                        &["mais", "tarde"],
                    ],
                )
        },
        TenseMood::PtImperativoAfirmativo => {
            full_lower.contains('!') || contains_any_token_phrase(&tokens, &[&["por", "favor"]])
        },
        TenseMood::EsPresenteIndicativo => contains_any_token_phrase(
            &tokens,
            &[
                &["todos", "los", "días"],
                &["todas", "las", "mañanas"],
                &["todas", "las", "tardes"],
                &["todas", "las", "noches"],
                &["todas", "las", "semanas"],
                &["todos", "los", "meses"],
                &["todos", "los", "lunes"],
                &["siempre"],
                &["normalmente"],
                &["generalmente"],
                &["habitualmente"],
                &["nunca"],
                &["a", "veces"],
                &["muchas", "veces"],
                &["frecuentemente"],
                &["los", "sábados"],
                &["los", "domingos"],
                &["cada", "día"],
                &["cada", "semana"],
                &["actualmente"],
                &["en", "españa"],
                &["en", "invierno"],
                &["en", "verano"],
            ],
        ),
        TenseMood::EsEstarGerundio => {
            full_lower.contains("mira,")
                || full_lower.contains("escucha,")
                || contains_any_token_phrase(
                    &tokens,
                    &[
                        &["ahora", "mismo"],
                        &["en", "este", "momento"],
                        &["ahora"],
                        &["todavía"],
                    ],
                )
        },
        TenseMood::EsPreteritoPerfectoCompuesto => contains_any_token_phrase(
            &tokens,
            &[
                &["hoy"],
                &["esta", "mañana"],
                &["esta", "tarde"],
                &["esta", "semana"],
                &["este", "mes"],
                &["este", "año"],
                &["todavía", "no"],
                &["ya"],
                &["últimamente"],
                &["alguna", "vez"],
                &["nunca"],
            ],
        ),
        TenseMood::EsPreteritoIndefinido => {
            contains_any_token_phrase(&tokens, ES_COMPLETED_PAST_CUES)
        },
        TenseMood::EsPreteritoImperfecto => {
            full_lower.contains("antes,")
                || contains_any_token_phrase(&tokens, ES_HABITUAL_PAST_CUES)
                || contains_any_token_phrase(
                    &tokens,
                    &[
                        &["todos", "los", "veranos"],
                        &["todos", "los", "inviernos"],
                        &["mientras"],
                    ],
                )
        },
        TenseMood::EsFuturoSimple => {
            has_standalone_spanish_tomorrow(&tokens)
                || contains_any_token_phrase(&tokens, ES_FUTURE_ONLY_PHRASES)
                || contains_any_token_phrase(
                    &tokens,
                    &[
                        &["pronto"],
                        &["dentro", "de"],
                        &["más", "tarde"],
                        &["dónde"],
                        &["quién"],
                        &["qué", "hora"],
                    ],
                )
        },
        TenseMood::EsImperativoAfirmativo => {
            full_lower.contains('!') || contains_any_token_phrase(&tokens, &[&["por", "favor"]])
        },
    };

    if !has_tense_cue {
        return Err(ContextVerificationError::MissingTenseCue { tense: spec.tense });
    }

    check_person_cues(spec)?;

    Ok(())
}

const PT_COMPLETED_PAST_CUES: &[&[&str]] = &[
    &["ontem"],
    &["anteontem"],
    &["na", "semana", "passada"],
    &["no", "mês", "passado"],
    &["no", "ano", "passado"],
    &["no", "domingo", "passado"],
    &["no", "sábado", "passado"],
    &["no", "verão", "passado"],
    &["há", "dois", "dias"],
    &["há", "três", "dias"],
    &["em", "2020"],
    &["em", "2022"],
    &["em", "2024"],
];

const PT_HABITUAL_PAST_CUES: &[&[&str]] = &[
    &["quando", "era", "criança"],
    &["quando", "eu", "era", "criança"],
    &["quando", "era", "jovem"],
    &["quando", "eu", "era", "jovem"],
    &["quando", "éramos", "crianças"],
    &["quando", "eram", "crianças"],
    &["antigamente"],
    &["dantes"],
    &["naquela", "época"],
    &["na", "infância"],
];

const PT_FUTURE_ONLY_PHRASES: &[&[&str]] = &[
    &["na", "próxima", "semana"],
    &["no", "próximo", "mês"],
    &["no", "próximo", "ano"],
    &["em", "2030"],
];

const ES_COMPLETED_PAST_CUES: &[&[&str]] = &[
    &["ayer"],
    &["anteayer"],
    &["anoche"],
    &["la", "semana", "pasada"],
    &["el", "mes", "pasado"],
    &["el", "año", "pasado"],
    &["el", "domingo", "pasado"],
    &["el", "sábado", "pasado"],
    &["el", "verano", "pasado"],
    &["hace", "dos", "días"],
    &["hace", "tres", "días"],
    &["en", "2020"],
    &["en", "2022"],
    &["en", "2024"],
];

const ES_HABITUAL_PAST_CUES: &[&[&str]] = &[
    &["cuando", "era", "niño"],
    &["cuando", "era", "niña"],
    &["cuando", "era", "joven"],
    &["cuando", "éramos", "niños"],
    &["cuando", "eran", "niños"],
    &["antiguamente"],
    &["en", "aquella", "época"],
    &["en", "la", "infancia"],
    &["de", "niño"],
    &["de", "niña"],
];

const ES_FUTURE_ONLY_PHRASES: &[&[&str]] = &[
    &["la", "próxima", "semana"],
    &["el", "próximo", "mes"],
    &["el", "próximo", "año"],
    &["en", "2030"],
];

/// Returns `true` when `mañana` appears as the standalone adverb "tomorrow",
/// excluding noun uses ("morning", such as `por la mañana`, `esta mañana`,
/// `de la mañana`) and deadline prepositional phrases (`para mañana`, `hasta mañana`).
fn has_standalone_spanish_tomorrow(tokens: &[String]) -> bool {
    tokens.iter().enumerate().any(|(idx, tok)| {
        if tok != "mañana" {
            return false;
        }
        let prev = idx
            .checked_sub(1)
            .and_then(|p| tokens.get(p))
            .map(String::as_str);
        !matches!(
            prev,
            Some(
                "la" | "esta"
                    | "esa"
                    | "aquella"
                    | "cada"
                    | "una"
                    | "toda"
                    | "otra"
                    | "buena"
                    | "primera"
                    | "última"
                    | "próxima"
                    | "pasada"
                    | "mi"
                    | "tu"
                    | "su"
                    | "nuestra"
                    | "para"
                    | "hasta"
            )
        )
    })
}

/// Returns `true` when `amanhã` appears as the standalone adverb "tomorrow",
/// excluding deadline prepositional phrases (`para amanhã`, `até amanhã`).
fn has_standalone_portuguese_tomorrow(tokens: &[String]) -> bool {
    tokens.iter().enumerate().any(|(idx, tok)| {
        if tok != "amanhã" {
            return false;
        }
        let prev = idx
            .checked_sub(1)
            .and_then(|p| tokens.get(p))
            .map(String::as_str);
        !matches!(prev, Some("para" | "até"))
    })
}

fn find_conflicting_tense_cue(tense: TenseMood, tokens: &[String]) -> Option<String> {
    match tense {
        TenseMood::PtPresenteIndicativo => find_first_token_phrase(tokens, PT_COMPLETED_PAST_CUES)
            .or_else(|| find_first_token_phrase(tokens, PT_HABITUAL_PAST_CUES))
            .or_else(|| find_pt_future_cue(tokens)),
        TenseMood::PtPreteritoPerfeitoSimples => find_pt_future_cue(tokens)
            .or_else(|| find_first_token_phrase(tokens, &[&["neste", "momento"]])),
        TenseMood::PtPreteritoImperfeito => find_pt_future_cue(tokens)
            .or_else(|| find_first_token_phrase(tokens, &[&["neste", "momento"]])),
        TenseMood::PtFuturoIndicativo => find_first_token_phrase(tokens, PT_COMPLETED_PAST_CUES)
            .or_else(|| find_first_token_phrase(tokens, PT_HABITUAL_PAST_CUES))
            .or_else(|| find_first_token_phrase(tokens, &[&["neste", "momento"]])),
        TenseMood::PtImperativoAfirmativo => {
            find_first_token_phrase(tokens, PT_COMPLETED_PAST_CUES)
                .or_else(|| find_first_token_phrase(tokens, PT_HABITUAL_PAST_CUES))
        },
        TenseMood::EsPresenteIndicativo => find_first_token_phrase(tokens, ES_COMPLETED_PAST_CUES)
            .or_else(|| find_first_token_phrase(tokens, ES_HABITUAL_PAST_CUES))
            .or_else(|| find_es_future_cue(tokens)),
        TenseMood::EsEstarGerundio => find_first_token_phrase(tokens, ES_COMPLETED_PAST_CUES)
            .or_else(|| find_first_token_phrase(tokens, ES_HABITUAL_PAST_CUES))
            .or_else(|| find_es_future_cue(tokens)),
        TenseMood::EsPreteritoPerfectoCompuesto => {
            find_first_token_phrase(tokens, ES_COMPLETED_PAST_CUES)
                .or_else(|| find_first_token_phrase(tokens, ES_HABITUAL_PAST_CUES))
                .or_else(|| find_es_future_cue(tokens))
        },
        TenseMood::EsPreteritoIndefinido => find_es_future_cue(tokens).or_else(|| {
            find_first_token_phrase(tokens, &[&["ahora", "mismo"], &["en", "este", "momento"]])
        }),
        TenseMood::EsPreteritoImperfecto => find_es_future_cue(tokens).or_else(|| {
            find_first_token_phrase(tokens, &[&["ahora", "mismo"], &["en", "este", "momento"]])
        }),
        TenseMood::EsFuturoSimple => find_first_token_phrase(tokens, ES_COMPLETED_PAST_CUES)
            .or_else(|| find_first_token_phrase(tokens, ES_HABITUAL_PAST_CUES))
            .or_else(|| {
                find_first_token_phrase(tokens, &[&["ahora", "mismo"], &["en", "este", "momento"]])
            }),
        TenseMood::EsImperativoAfirmativo => {
            find_first_token_phrase(tokens, ES_COMPLETED_PAST_CUES)
                .or_else(|| find_first_token_phrase(tokens, ES_HABITUAL_PAST_CUES))
        },
    }
}

fn find_pt_future_cue(tokens: &[String]) -> Option<String> {
    if has_standalone_portuguese_tomorrow(tokens) {
        return Some("amanhã".to_owned());
    }
    find_first_token_phrase(tokens, PT_FUTURE_ONLY_PHRASES)
}

fn find_es_future_cue(tokens: &[String]) -> Option<String> {
    if has_standalone_spanish_tomorrow(tokens) {
        return Some("mañana".to_owned());
    }
    find_first_token_phrase(tokens, ES_FUTURE_ONLY_PHRASES)
}

fn contains_token_sequence(tokens: &[String], phrase: &[&str]) -> bool {
    if phrase.is_empty() || phrase.len() > tokens.len() {
        return false;
    }
    tokens
        .windows(phrase.len())
        .any(|window| window.iter().zip(phrase.iter()).all(|(a, b)| a == b))
}

fn contains_any_token_phrase(tokens: &[String], phrases: &[&[&str]]) -> bool {
    phrases
        .iter()
        .any(|phrase| contains_token_sequence(tokens, phrase))
}

fn find_first_token_phrase(tokens: &[String], phrases: &[&[&str]]) -> Option<String> {
    phrases
        .iter()
        .find(|phrase| contains_token_sequence(tokens, phrase))
        .map(|phrase| phrase.join(" "))
}

fn check_person_cues(spec: &ContextQuestionSpec) -> Result<(), ContextVerificationError> {
    if spec.tense.is_imperative() {
        return check_imperative_person_cues(spec);
    }

    let subject_tokens = extract_subject_tokens(spec);

    if let Some(conflict) =
        find_conflicting_subject_pronoun(spec.language, spec.person, &subject_tokens)
    {
        return Err(ContextVerificationError::ConflictingPersonCue {
            person: spec.person,
            cue: conflict.to_owned(),
        });
    }

    let has_person_cue = match (spec.language, spec.person) {
        (Language::PortuguesePt, PersonNumber::FirstSingular) => {
            contains_any_token(&subject_tokens, &["eu"])
        },
        (Language::PortuguesePt, PersonNumber::SecondSingular) => {
            contains_any_token(&subject_tokens, &["tu"])
        },
        (Language::PortuguesePt, PersonNumber::ThirdSingular) => {
            // Allow explicit 3sg pronouns, named subjects, singular nouns, or impersonal weather/haver.
            matches!(spec.infinitive.as_str(), "chover" | "nevar" | "haver")
                || contains_any_token(&subject_tokens, PT_THIRD_SINGULAR_SUBJECTS)
        },
        (Language::PortuguesePt, PersonNumber::FirstPlural) => {
            contains_any_token(&subject_tokens, &["nós"])
        },
        (Language::PortuguesePt, PersonNumber::ThirdPlural) => {
            contains_any_token(&subject_tokens, PT_THIRD_PLURAL_SUBJECTS)
        },
        (Language::SpanishEs, PersonNumber::FirstSingular) => {
            contains_any_token(&subject_tokens, &["yo"])
        },
        (Language::SpanishEs, PersonNumber::SecondSingular) => {
            contains_any_token(&subject_tokens, &["tú"])
        },
        (Language::SpanishEs, PersonNumber::ThirdSingular) => {
            matches!(spec.infinitive.as_str(), "llover" | "nevar" | "haber")
                || contains_any_token(&subject_tokens, ES_THIRD_SINGULAR_SUBJECTS)
        },
        (Language::SpanishEs, PersonNumber::FirstPlural) => {
            contains_any_token(&subject_tokens, &["nosotros", "nosotras"])
        },
        (Language::SpanishEs, PersonNumber::ThirdPlural) => {
            contains_any_token(&subject_tokens, ES_THIRD_PLURAL_SUBJECTS)
        },
    };

    if !has_person_cue {
        return Err(ContextVerificationError::MissingPersonCue {
            person: spec.person,
        });
    }

    Ok(())
}

fn check_imperative_person_cues(
    spec: &ContextQuestionSpec,
) -> Result<(), ContextVerificationError> {
    let full = format!("{} {}", spec.sentence_before, spec.sentence_after);
    let all_tokens = tokenize(&full);
    let non_prep_tokens = extract_non_prepositional_tokens(&full, spec.language);

    let conflicting: &[&str] = match (spec.language, spec.person) {
        (Language::PortuguesePt, PersonNumber::SecondSingular) => &[
            "você", "vocês", "senhor", "senhora", "senhores", "senhoras", "dona", "doutor",
            "doutora",
        ],
        (Language::PortuguesePt, PersonNumber::ThirdSingular) => {
            &["tu", "vocês", "senhores", "senhoras", "meninos", "meninas"]
        },
        (Language::PortuguesePt, PersonNumber::ThirdPlural) => &[
            "tu", "você", "senhor", "senhora", "dona", "doutor", "doutora",
        ],
        (Language::SpanishEs, PersonNumber::SecondSingular) => &[
            "usted", "ustedes", "señor", "señora", "señores", "señoras", "doctor", "doctora",
        ],
        (Language::SpanishEs, PersonNumber::ThirdSingular) => &[
            "tú", "ustedes", "señores", "señoras", "chicos", "chicas", "niños", "niñas",
        ],
        (Language::SpanishEs, PersonNumber::ThirdPlural) => {
            &["tú", "usted", "señor", "señora", "doctor", "doctora"]
        },
        _ => &[],
    };
    if let Some(tok) = non_prep_tokens
        .iter()
        .find(|t| conflicting.contains(&t.as_str()))
    {
        return Err(ContextVerificationError::ConflictingPersonCue {
            person: spec.person,
            cue: tok.clone(),
        });
    }

    let has_person_cue = match (spec.language, spec.person) {
        (Language::PortuguesePt, PersonNumber::SecondSingular) => {
            contains_any_token(
                &non_prep_tokens,
                &[
                    "ana", "joão", "pedro", "maria", "carlos", "sofia", "tiago", "inês", "miguel",
                    "rita", "filho", "filha", "irmão", "irmã", "tu",
                ],
            ) || contains_any_token(&all_tokens, &["teu", "tua", "teus", "tuas"])
        },
        (Language::PortuguesePt, PersonNumber::ThirdSingular) => contains_any_token(
            &non_prep_tokens,
            &["senhor", "senhora", "dona", "doutor", "doutora", "você"],
        ),
        (Language::PortuguesePt, PersonNumber::ThirdPlural) => contains_any_token(
            &non_prep_tokens,
            &[
                "meninos", "meninas", "amigos", "amigas", "senhores", "senhoras", "alunos",
                "vocês", "todos",
            ],
        ),
        (Language::SpanishEs, PersonNumber::SecondSingular) => {
            contains_any_token(
                &non_prep_tokens,
                &[
                    "ana", "juan", "pedro", "maría", "carlos", "sofía", "pablo", "elena", "lucía",
                    "miguel", "javier", "laura", "david", "hijo", "hija", "hermano", "hermana",
                    "tú",
                ],
            ) || contains_any_token(&all_tokens, &["tu", "tus"])
        },
        (Language::SpanishEs, PersonNumber::ThirdSingular) => contains_any_token(
            &non_prep_tokens,
            &["señor", "señora", "usted", "doctor", "doctora"],
        ),
        (Language::SpanishEs, PersonNumber::ThirdPlural) => contains_any_token(
            &non_prep_tokens,
            &[
                "chicos", "chicas", "niños", "niñas", "amigos", "amigas", "señores", "señoras",
                "ustedes", "todos",
            ],
        ),
        _ => false,
    };

    if !has_person_cue {
        return Err(ContextVerificationError::MissingPersonCue {
            person: spec.person,
        });
    }

    Ok(())
}

/// Extracts candidate subject tokens from the blank's own active clause,
/// excluding nouns governed by prepositions (such as `con mi amigo` or `no restaurante`).
///
/// Post-verbal subjects in `sentence_after` (up to the first preposition or
/// clause boundary) are inspected only when the pre-blank clause contains no
/// subject cue AND the clause is either an inverted question ending with `?`
/// (for example, `Onde ___ o João a esta hora?` or `¿Hoy ___ tú esa música?`)
/// or an existential/presentational verb (`existir`) whose subject naturally
/// follows the verb (for example, `En España siempre ___ muchas fiestas populares.`).
fn extract_subject_tokens(spec: &ContextQuestionSpec) -> Vec<String> {
    let active_before = active_clause_before(&spec.sentence_before);
    let before_tokens = extract_non_prepositional_tokens(active_before, spec.language);

    let allows_post_verbal_subject =
        spec.sentence_after.trim_end().ends_with('?') || spec.infinitive.as_str() == "existir";

    if allows_post_verbal_subject && !has_any_subject_token(spec.language, &before_tokens) {
        let mut combined = before_tokens;
        combined.extend(extract_leading_subject_after(
            &spec.sentence_after,
            spec.language,
        ));
        combined
    } else {
        before_tokens
    }
}

fn active_clause_before(sentence_before: &str) -> &str {
    sentence_before
        .rsplit([',', ';', ':', '.', '?', '!'])
        .next()
        .unwrap_or(sentence_before)
}

fn is_preposition(language: Language, token: &str, next: Option<&str>) -> bool {
    match language {
        Language::PortuguesePt => {
            if token == "a" {
                // Bare `a` before a noun or possessive (`a Maria`, `a minha mãe`) is the
                // feminine definite article; before indefinites/demonstratives/pronouns it is
                // the preposition `a`.
                return matches!(
                    next,
                    Some(
                        "um" | "uma"
                            | "uns"
                            | "umas"
                            | "este"
                            | "esta"
                            | "estes"
                            | "estas"
                            | "esse"
                            | "essa"
                            | "esses"
                            | "essas"
                            | "aquele"
                            | "aquela"
                            | "aqueles"
                            | "aquelas"
                            | "cada"
                            | "todo"
                            | "toda"
                            | "todos"
                            | "todas"
                            | "quem"
                            | "ninguém"
                            | "alguém"
                            | "ele"
                            | "ela"
                            | "eles"
                            | "elas"
                            | "você"
                            | "vocês"
                    )
                );
            }
            matches!(
                token,
                "ao" | "aos"
                    | "à"
                    | "às"
                    | "após"
                    | "até"
                    | "com"
                    | "contra"
                    | "de"
                    | "do"
                    | "da"
                    | "dos"
                    | "das"
                    | "deste"
                    | "desta"
                    | "destes"
                    | "destas"
                    | "desse"
                    | "dessa"
                    | "desses"
                    | "dessas"
                    | "daquele"
                    | "daquela"
                    | "daqueles"
                    | "daquelas"
                    | "desde"
                    | "durante"
                    | "em"
                    | "no"
                    | "na"
                    | "nos"
                    | "nas"
                    | "num"
                    | "numa"
                    | "nuns"
                    | "numas"
                    | "neste"
                    | "nesta"
                    | "nestes"
                    | "nestas"
                    | "nesse"
                    | "nessa"
                    | "nesses"
                    | "nessas"
                    | "naquele"
                    | "naquela"
                    | "naqueles"
                    | "naquelas"
                    | "entre"
                    | "para"
                    | "perante"
                    | "por"
                    | "pelo"
                    | "pela"
                    | "pelos"
                    | "pelas"
                    | "sem"
                    | "sob"
                    | "sobre"
            )
        },
        Language::SpanishEs => matches!(
            token,
            "a" | "al"
                | "ante"
                | "bajo"
                | "con"
                | "contra"
                | "de"
                | "del"
                | "desde"
                | "durante"
                | "en"
                | "entre"
                | "hacia"
                | "hasta"
                | "para"
                | "por"
                | "según"
                | "sin"
                | "sobre"
                | "tras"
        ),
    }
}

fn is_pp_modifier(token: &str) -> bool {
    matches!(
        token,
        "o" | "a"
            | "os"
            | "as"
            | "um"
            | "uma"
            | "uns"
            | "umas"
            | "el"
            | "la"
            | "los"
            | "las"
            | "un"
            | "una"
            | "unos"
            | "unas"
            | "meu"
            | "minha"
            | "meus"
            | "minhas"
            | "teu"
            | "tua"
            | "teus"
            | "tuas"
            | "seu"
            | "sua"
            | "seus"
            | "suas"
            | "nosso"
            | "nossa"
            | "nossos"
            | "nossas"
            | "mi"
            | "mis"
            | "tu"
            | "tus"
            | "su"
            | "sus"
            | "nuestro"
            | "nuestra"
            | "nuestros"
            | "nuestras"
            | "este"
            | "esta"
            | "estes"
            | "estas"
            | "estos"
            | "ese"
            | "esa"
            | "esos"
            | "esas"
            | "esse"
            | "essa"
            | "esses"
            | "essas"
            | "aquel"
            | "aquella"
            | "aquellos"
            | "aquellas"
            | "aquele"
            | "aquela"
            | "aqueles"
            | "aquelas"
            | "todo"
            | "toda"
            | "todos"
            | "todas"
            | "cada"
            | "muito"
            | "muita"
            | "muitos"
            | "muitas"
            | "mucho"
            | "mucha"
            | "muchos"
            | "muchas"
            | "outro"
            | "outra"
            | "outros"
            | "outras"
            | "otro"
            | "otra"
            | "otros"
            | "otras"
            | "próximo"
            | "próxima"
            | "próximos"
            | "próximas"
            | "passado"
            | "passada"
            | "pasado"
            | "pasada"
            | "último"
            | "última"
            | "novo"
            | "nova"
            | "nuevo"
            | "nueva"
            | "velho"
            | "velha"
            | "viejo"
            | "vieja"
            | "grande"
            | "gran"
            | "pequeno"
            | "pequena"
            | "pequeño"
            | "pequeña"
            | "bom"
            | "boa"
            | "buen"
            | "buena"
            | "mesmo"
            | "mesma"
            | "mismo"
            | "misma"
            | "primeiro"
            | "primeira"
            | "primero"
            | "primera"
    )
}

fn is_plural_cardinal(token: &str) -> bool {
    matches!(
        token,
        "dois"
            | "duas"
            | "três"
            | "dos"
            | "tres"
            | "quatro"
            | "cuatro"
            | "cinco"
            | "seis"
            | "sete"
            | "siete"
            | "oito"
            | "ocho"
            | "nove"
            | "nueve"
            | "dez"
            | "diez"
            | "onze"
            | "once"
            | "doze"
            | "doce"
    )
}

fn is_clock_hour(token: &str) -> bool {
    matches!(token, "uma" | "una")
        || is_plural_cardinal(token)
        || (token.bytes().all(|b| b.is_ascii_digit()) && matches!(token.parse::<u8>(), Ok(1..=24)))
}

fn is_honorific_title(token: &str) -> bool {
    matches!(
        token,
        "senhor"
            | "senhora"
            | "dona"
            | "doutor"
            | "doutora"
            | "señor"
            | "señora"
            | "don"
            | "doña"
            | "doctor"
            | "doctora"
    )
}

fn is_determiner(token: &str) -> bool {
    matches!(
        token,
        "o" | "a"
            | "os"
            | "as"
            | "um"
            | "uma"
            | "uns"
            | "umas"
            | "el"
            | "la"
            | "los"
            | "las"
            | "un"
            | "una"
            | "unos"
            | "unas"
            | "meu"
            | "minha"
            | "meus"
            | "minhas"
            | "teu"
            | "tua"
            | "teus"
            | "tuas"
            | "seu"
            | "sua"
            | "seus"
            | "suas"
            | "nosso"
            | "nossa"
            | "nossos"
            | "nossas"
            | "mi"
            | "mis"
            | "tu"
            | "tus"
            | "su"
            | "sus"
            | "nuestro"
            | "nuestra"
            | "nuestros"
            | "nuestras"
            | "este"
            | "esta"
            | "estes"
            | "estas"
            | "estos"
            | "ese"
            | "esa"
            | "esos"
            | "esas"
            | "esse"
            | "essa"
            | "esses"
            | "essas"
            | "aquel"
            | "aquella"
            | "aquellos"
            | "aquellas"
            | "aquele"
            | "aquela"
            | "aqueles"
            | "aquelas"
    )
}

fn is_conjunction(token: &str) -> bool {
    matches!(token, "e" | "y" | "ou" | "o" | "mas" | "pero")
}

fn is_quantified_plural_oblique_pronoun(
    language: Language,
    quantifier: &str,
    pronoun: &str,
) -> bool {
    match (language, quantifier) {
        (Language::PortuguesePt, "todos") => matches!(pronoun, "eles" | "nós" | "vocês"),
        (Language::PortuguesePt, "todas") => matches!(pronoun, "elas" | "vocês"),
        (Language::SpanishEs, "todos") => matches!(pronoun, "ellos" | "nosotros" | "ustedes"),
        (Language::SpanishEs, "todas") => matches!(pronoun, "ellas" | "nosotras" | "ustedes"),
        _ => false,
    }
}
fn is_nominative_only_pronoun(language: Language, token: &str) -> bool {
    match language {
        Language::PortuguesePt => matches!(token, "eu" | "tu"),
        Language::SpanishEs => matches!(token, "yo" | "tú"),
    }
}

fn is_subject_pronoun(language: Language, token: &str) -> bool {
    match language {
        Language::PortuguesePt => matches!(
            token,
            "eu" | "tu" | "ele" | "ela" | "você" | "nós" | "eles" | "elas" | "vocês"
        ),
        Language::SpanishEs => matches!(
            token,
            "yo" | "tú"
                | "él"
                | "ella"
                | "usted"
                | "nosotros"
                | "nosotras"
                | "ellos"
                | "ellas"
                | "ustedes"
        ),
    }
}

/// Consumes a clock-time prepositional phrase (`a las ocho`, `a la una`,
/// `às oito`, `à uma`, plus optional `horas`, `en punto` / `em ponto`, or
/// `y media` / `e meia` / `menos cuarto`) and returns the index immediately
/// following the time expression.
fn consume_clock_time_pp(tokens: &[String], start: usize, language: Language) -> Option<usize> {
    let mut i = match language {
        Language::SpanishEs => {
            if tokens.get(start).map(String::as_str) == Some("a")
                && matches!(
                    tokens.get(start + 1).map(String::as_str),
                    Some("la" | "las")
                )
                && tokens
                    .get(start + 2)
                    .is_some_and(|h| is_clock_hour(h.as_str()))
            {
                start + 3
            } else {
                return None;
            }
        },
        Language::PortuguesePt => {
            if matches!(tokens.get(start).map(String::as_str), Some("à" | "às"))
                && tokens
                    .get(start + 1)
                    .is_some_and(|h| is_clock_hour(h.as_str()))
            {
                start + 2
            } else {
                return None;
            }
        },
    };

    if tokens.get(i).map(String::as_str) == Some("horas") {
        i += 1;
    } else if matches!(
        (
            tokens.get(i).map(String::as_str),
            tokens.get(i + 1).map(String::as_str)
        ),
        (Some("en"), Some("punto")) | (Some("em"), Some("ponto"))
    ) {
        i += 2;
    } else if matches!(
        (
            tokens.get(i).map(String::as_str),
            tokens.get(i + 1).map(String::as_str),
            tokens.get(i + 2).map(String::as_str),
        ),
        (Some("e"), Some("um"), Some("quarto"))
    ) {
        i += 3;
    } else if matches!(tokens.get(i).map(String::as_str), Some("y" | "e" | "menos"))
        && matches!(
            tokens.get(i + 1).map(String::as_str),
            Some(
                "media"
                    | "meia"
                    | "cuarto"
                    | "quarto"
                    | "cinco"
                    | "diez"
                    | "dez"
                    | "quince"
                    | "quinze"
                    | "veinte"
                    | "vinte"
                    | "veinticinco"
            )
        )
    {
        i += 2;
    }

    Some(i)
}

/// Consumes a prepositional phrase beginning at `tokens[start]` without
/// swallowing a following clause subject (such as `ella` in `a las ocho ella`).
fn consume_prepositional_phrase(tokens: &[String], start: usize, language: Language) -> usize {
    if let Some(after_time) = consume_clock_time_pp(tokens, start, language) {
        return after_time;
    }

    let mut i = start + 1;
    let mut last_modifier: Option<&str> = None;
    while i < tokens.len() && is_pp_modifier(tokens[i].as_str()) {
        last_modifier = Some(tokens[i].as_str());
        i += 1;
    }

    // Handle a plural cardinal numeral quantifying a PP noun (for example, `durante dos horas`),
    // only consuming a following plural noun (ending in `-s`) and never a subject pronoun,
    // determiner, preposition, or singular proper name (for example, `antes de las ocho María`).
    if i < tokens.len() && is_plural_cardinal(tokens[i].as_str()) {
        i += 1;
        if let Some(head) = tokens.get(i) {
            let next = tokens.get(i + 1).map(String::as_str);
            if head.ends_with('s')
                && !is_subject_pronoun(language, head.as_str())
                && !is_determiner(head.as_str())
                && !is_preposition(language, head.as_str(), next)
                && !is_conjunction(head.as_str())
            {
                i += 1;
            }
        }
        return i;
    }

    if let Some(head) = tokens.get(i) {
        let head_str = head.as_str();
        let next = tokens.get(i + 1).map(String::as_str);
        let blocked_pronoun = match last_modifier {
            Some(modifier) => {
                is_subject_pronoun(language, head_str)
                    && !is_quantified_plural_oblique_pronoun(language, modifier, head_str)
            },
            None => is_nominative_only_pronoun(language, head_str),
        };
        if !blocked_pronoun && !is_preposition(language, head_str, next) {
            i += 1;
            // Honorific titles inside a PP (`com o senhor João`) may be followed by a proper name,
            // but must never swallow a following subject pronoun, determiner, or preposition.
            if is_honorific_title(head_str)
                && let Some(name) = tokens.get(i)
            {
                let after_name = tokens.get(i + 1).map(String::as_str);
                if !is_subject_pronoun(language, name.as_str())
                    && !is_determiner(name.as_str())
                    && !is_preposition(language, name.as_str(), after_name)
                    && !is_conjunction(name.as_str())
                {
                    i += 1;
                }
            }
        }
    }

    i
}

/// Returns tokens from `text` that are not governed by a preposition and are
/// not the temporal determiner `todos` in `todos os/as/los/las <noun>`.
fn extract_non_prepositional_tokens(text: &str, language: Language) -> Vec<String> {
    let tokens = tokenize(text);
    let mut out = Vec::with_capacity(tokens.len());
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].as_str();
        let next = tokens.get(i + 1).map(String::as_str);
        if is_preposition(language, tok, next) {
            i = consume_prepositional_phrase(&tokens, i, language);
            continue;
        }
        // `todos os dias` / `todos los días` uses `todos` as a determiner, not the 3pl subject pronoun.
        if tok == "todos"
            && matches!(
                tokens.get(i + 1).map(String::as_str),
                Some("os" | "as" | "los" | "las")
            )
        {
            i += 2;
            continue;
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}

/// Extracts the leading non-prepositional tokens immediately after the blank
/// in an inverted question (stopping at the first clause boundary or preposition).
fn extract_leading_subject_after(sentence_after: &str, language: Language) -> Vec<String> {
    let leading_clause = sentence_after
        .split([',', ';', ':', '.', '?', '!'])
        .next()
        .unwrap_or(sentence_after);
    let tokens = tokenize(leading_clause);
    let mut out = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        let next = tokens.get(idx + 1).map(String::as_str);
        if is_preposition(language, tok.as_str(), next) {
            break;
        }
        out.push(tok.clone());
    }
    out
}

fn has_any_subject_token(language: Language, tokens: &[String]) -> bool {
    match language {
        Language::PortuguesePt => {
            contains_any_token(tokens, &["eu", "tu", "nós"])
                || contains_any_token(tokens, PT_THIRD_SINGULAR_SUBJECTS)
                || contains_any_token(tokens, PT_THIRD_PLURAL_SUBJECTS)
        },
        Language::SpanishEs => {
            contains_any_token(tokens, &["yo", "tú", "nosotros", "nosotras"])
                || contains_any_token(tokens, ES_THIRD_SINGULAR_SUBJECTS)
                || contains_any_token(tokens, ES_THIRD_PLURAL_SUBJECTS)
        },
    }
}

fn find_conflicting_subject_pronoun(
    language: Language,
    target_person: PersonNumber,
    subject_tokens: &[String],
) -> Option<&str> {
    let pronouns_by_person: &[(PersonNumber, &[&str])] = match language {
        Language::PortuguesePt => &[
            (PersonNumber::FirstSingular, &["eu"]),
            (PersonNumber::SecondSingular, &["tu"]),
            (PersonNumber::ThirdSingular, &["ele", "ela", "você"]),
            (PersonNumber::FirstPlural, &["nós"]),
            (PersonNumber::ThirdPlural, &["eles", "elas", "vocês"]),
        ],
        Language::SpanishEs => &[
            (PersonNumber::FirstSingular, &["yo"]),
            (PersonNumber::SecondSingular, &["tú"]),
            (PersonNumber::ThirdSingular, &["él", "ella", "usted"]),
            (PersonNumber::FirstPlural, &["nosotros", "nosotras"]),
            (PersonNumber::ThirdPlural, &["ellos", "ellas", "ustedes"]),
        ],
    };

    for tok in subject_tokens {
        for &(person, pronouns) in pronouns_by_person {
            if person != target_person && pronouns.contains(&tok.as_str()) {
                return Some(tok.as_str());
            }
        }
    }
    None
}

const PT_THIRD_SINGULAR_SUBJECTS: &[&str] = &[
    "ele",
    "ela",
    "você",
    "joão",
    "maria",
    "ana",
    "pedro",
    "carlos",
    "sofia",
    "inês",
    "tiago",
    "miguel",
    "rita",
    "pai",
    "mãe",
    "irmão",
    "irmã",
    "filho",
    "filha",
    "amigo",
    "amiga",
    "professor",
    "professora",
    "médico",
    "médica",
    "chefe",
    "loja",
    "comboio",
    "autocarro",
    "filme",
    "aula",
    "escola",
    "criança",
    "bebé",
    "cão",
    "gato",
    "carro",
    "livro",
    "restaurante",
    "hotel",
    "empresa",
    "quem",
    "ninguém",
    "alguém",
    "senhor",
    "senhora",
    "vizinho",
    "vizinha",
    "tempo",
    "preço",
    "conta",
    "água",
    "sol",
    "vento",
    "avô",
    "avó",
    "marido",
    "mulher",
    "homem",
    "rapaz",
    "rapariga",
    "aluno",
    "aluna",
    "cliente",
    "gerente",
    "avião",
    "festa",
    "curso",
    "museu",
    "regra",
    "roupa",
    "neve",
    "programa",
    "bilhete",
    "diretor",
    "sobrinha",
    "bairro",
    "motorista",
];

const PT_THIRD_PLURAL_SUBJECTS: &[&str] = &[
    "eles",
    "elas",
    "vocês",
    "pais",
    "filhos",
    "filhas",
    "irmãos",
    "irmãs",
    "amigos",
    "amigas",
    "alunos",
    "alunas",
    "professores",
    "crianças",
    "pessoas",
    "meninos",
    "meninas",
    "colegas",
    "vizinhos",
    "lojas",
    "comboios",
    "carros",
    "clientes",
    "turistas",
    "cães",
    "gatos",
    "senhores",
    "senhoras",
    "todos",
    "primos",
    "primas",
    "tradições",
];

const ES_THIRD_SINGULAR_SUBJECTS: &[&str] = &[
    "él",
    "ella",
    "usted",
    "juan",
    "maría",
    "ana",
    "pedro",
    "carlos",
    "sofía",
    "pablo",
    "elena",
    "lucía",
    "miguel",
    "javier",
    "laura",
    "david",
    "carmen",
    "padre",
    "madre",
    "hermano",
    "hermana",
    "hijo",
    "hija",
    "amigo",
    "amiga",
    "profesor",
    "profesora",
    "médico",
    "médica",
    "jefe",
    "jefa",
    "tienda",
    "tren",
    "autobús",
    "película",
    "clase",
    "escuela",
    "niño",
    "niña",
    "bebé",
    "perro",
    "gato",
    "coche",
    "libro",
    "restaurante",
    "hotel",
    "empresa",
    "quién",
    "nadie",
    "alguien",
    "señor",
    "señora",
    "vecino",
    "vecina",
    "tiempo",
    "precio",
    "cuenta",
    "agua",
    "sol",
    "viento",
    "abuelo",
    "abuela",
    "marido",
    "mujer",
    "hombre",
    "chico",
    "chica",
    "alumno",
    "alumna",
    "estudiante",
    "cliente",
    "director",
    "directora",
    "camarero",
    "fiesta",
    "familia",
    "examen",
    "biblioteca",
    "regla",
    "lluvia",
    "mercado",
    "barrio",
    "piso",
    "turista",
    "jorge",
    "isabel",
    "programa",
];

const ES_THIRD_PLURAL_SUBJECTS: &[&str] = &[
    "ellos",
    "ellas",
    "ustedes",
    "padres",
    "hijos",
    "hijas",
    "hermanos",
    "hermanas",
    "amigos",
    "amigas",
    "alumnos",
    "alumnas",
    "estudiantes",
    "profesores",
    "niños",
    "niñas",
    "personas",
    "chicos",
    "chicas",
    "compañeros",
    "vecinos",
    "tiendas",
    "trenes",
    "coches",
    "clientes",
    "turistas",
    "perros",
    "gatos",
    "señores",
    "señoras",
    "todos",
    "fiestas",
];

fn contains_any_token(tokens: &[String], candidates: &[&str]) -> bool {
    tokens.iter().any(|t| candidates.contains(&t.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::build_ground_truth;

    fn verifier() -> ContextVerifier {
        ContextVerifier::new(&build_ground_truth())
    }

    #[test]
    fn accepts_valid_portuguese_enclisis_and_proclisis() {
        let v = verifier();

        let enclisis = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("levantar-se").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias eu ".into(),
            sentence_after: " às sete horas.".into(),
            answer_override: None,
        };
        let ok = v.verify_one(&enclisis).unwrap();
        assert_eq!(ok.expected_answer.as_str(), "levanto-me");

        let proclisis = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("levantar-se").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstPlural,
            cefr_level: CefrLevel::A1,
            sentence_before: "Aos domingos nós nunca ".into(),
            sentence_after: " cedo.".into(),
            answer_override: Some(ConjugatedForm::new("nos levantamos").unwrap()),
        };
        let ok2 = v.verify_one(&proclisis).unwrap();
        assert_eq!(ok2.expected_answer.as_str(), "nos levantamos");
    }

    #[test]
    fn rejects_missing_or_mismatched_proclisis_override() {
        let v = verifier();
        let missing = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("levantar-se").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias eu não ".into(),
            sentence_after: " tarde.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&missing),
            Err(ContextVerificationError::MissingProclisisOverride { .. })
        ));

        let wrong = ContextQuestionSpec {
            answer_override: Some(ConjugatedForm::new("levanto-me").unwrap()),
            ..missing
        };
        assert!(matches!(
            v.verify_one(&wrong),
            Err(ContextVerificationError::MismatchedProclisisOverride { .. })
        ));
    }

    #[test]
    fn rejects_mesoclisis() {
        let v = verifier();
        let spec = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("levantar-se").unwrap(),
            tense: TenseMood::PtFuturoIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Amanhã eu ".into(),
            sentence_after: " cedo.".into(),
            answer_override: Some(ConjugatedForm::new("levantar-me-ei").unwrap()),
        };
        assert!(matches!(
            v.verify_one(&spec),
            Err(ContextVerificationError::MesoclisisForbidden(_))
        ));
    }

    #[test]
    fn rejects_brazilian_portuguese_and_latam_spanish_markers() {
        let v = verifier();

        let br_lex = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("tomar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias eu ".into(),
            sentence_after: " o ônibus para casa.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&br_lex),
            Err(ContextVerificationError::DialectViolation { .. })
        ));

        let br_gerund = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Agora eu estou falando e ".into(),
            sentence_after: " muito.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&br_gerund),
            Err(ContextVerificationError::DialectViolation { .. })
        ));

        let latam = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("comprar").unwrap(),
            tense: TenseMood::EsPreteritoIndefinido,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ayer yo ".into(),
            sentence_after: " una computadora nueva.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&latam),
            Err(ContextVerificationError::DialectViolation { .. })
        ));
    }

    #[test]
    fn rejects_above_cefr_vocabulary_and_above_cefr_verb() {
        let v = verifier();

        // Unknown / C1 vocabulary word in an A1 sentence.
        let hard_word = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Siempre yo ".into(),
            sentence_after: " sobre epistemología.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&hard_word),
            Err(ContextVerificationError::VocabularyCeilingExceeded { .. })
        ));

        // A2 verb placed inside an A1 question.
        let a2_verb_in_a1 = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("agradecer").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias eu ".into(),
            sentence_after: " a ajuda.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&a2_verb_in_a1),
            Err(ContextVerificationError::VerbExceedsQuestionCefr { .. })
        ));
    }

    #[test]
    fn rejects_ambiguous_blanks_lacking_tense_or_person_cues() {
        let v = verifier();

        let no_tense_cue = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPreteritoPerfeitoSimples,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Eu ".into(),
            sentence_after: " com o meu amigo.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&no_tense_cue),
            Err(ContextVerificationError::MissingTenseCue { .. })
        ));

        let no_person_cue = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPreteritoIndefinido,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ayer ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&no_person_cue),
            Err(ContextVerificationError::MissingPersonCue { .. })
        ));
    }

    #[test]
    fn rejects_object_nouns_and_conflicting_subject_pronouns() {
        let v = verifier();

        // Explicit 1sg subject `yo` with a 3sg noun (`amigo`) inside a trailing prepositional phrase
        // must NOT pass as a ThirdSingular context.
        let conflicting_pronoun = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días yo ".into(),
            sentence_after: " con mi amigo.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&conflicting_pronoun),
            Err(ContextVerificationError::ConflictingPersonCue {
                person: PersonNumber::ThirdSingular,
                ref cue,
            }) if cue == "yo"
        ));

        // Prepositional object noun before or after the blank without a real subject must fail.
        let pp_object_after = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días ".into(),
            sentence_after: " con mi amigo.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&pp_object_after),
            Err(ContextVerificationError::MissingPersonCue {
                person: PersonNumber::ThirdSingular,
            })
        ));

        let pp_object_before = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias com o meu amigo ".into(),
            sentence_after: " português.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&pp_object_before),
            Err(ContextVerificationError::MissingPersonCue {
                person: PersonNumber::ThirdSingular,
            })
        ));

        // Temporal quantifier `todos los días` must not satisfy ThirdPlural without a plural subject.
        let todos_temporal = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdPlural,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días ".into(),
            sentence_after: " español.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&todos_temporal),
            Err(ContextVerificationError::MissingPersonCue {
                person: PersonNumber::ThirdPlural,
            })
        ));

        // Inverted questions with post-verbal subjects must still pass.
        let inverted_pt = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("estar").unwrap(),
            tense: TenseMood::PtFuturoIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Onde ".into(),
            sentence_after: " o João a esta hora da noite?".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&inverted_pt).is_ok());

        let inverted_es = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("oír").unwrap(),
            tense: TenseMood::EsPreteritoPerfectoCompuesto,
            person: PersonNumber::SecondSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "¿Hoy ".into(),
            sentence_after: " tú esa música en la radio?".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&inverted_es).is_ok());

        // Portuguese feminine definite article `a` (`a Maria`) must not be stripped as a preposition.
        let pt_fem_article = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("trabalhar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Normalmente a Maria ".into(),
            sentence_after: " num escritório.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&pt_fem_article).is_ok());

        // Existential `existir` with a post-verbal subject must pass.
        let existential_es = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("existir").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdPlural,
            cefr_level: CefrLevel::A2,
            sentence_before: "En España siempre ".into(),
            sentence_after: " muchas fiestas populares.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&existential_es).is_ok());

        // Clock-time prepositional phrases (`a las ocho`, `a la una`, `às oito`, `às oito e meia`)
        // must stop at the end of the time expression and preserve the following subject.
        let es_clock_pronoun = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días a las ocho ella ".into(),
            sentence_after: " español.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_clock_pronoun).is_ok());

        let es_clock_noun = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("abrir").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días a las ocho la tienda ".into(),
            sentence_after: " sus puertas.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_clock_noun).is_ok());

        let es_clock_one = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("comer").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días a la una yo ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_clock_one).is_ok());

        let pt_clock_pronoun = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("trabalhar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias às oito e meia ela ".into(),
            sentence_after: " em casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&pt_clock_pronoun).is_ok());

        // Prepositional phrase with a cardinal numeral (`durante dos horas`) must still preserve
        // the following subject.
        let es_duration_pronoun = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("estudiar").unwrap(),
            tense: TenseMood::EsPreteritoIndefinido,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ayer durante dos horas ella ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_duration_pronoun).is_ok());

        // `antes de las ocho María` must not swallow the singular proper-name subject `María`.
        let es_before_eight_name = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("trabajar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días antes de las ocho María ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_before_eight_name).is_ok());

        // Quantified plural object pronouns inside a PP (`con todos ellos`, `com todas elas`)
        // belong to the PP and must NOT trigger a conflicting subject cue.
        let es_quantified_object_pronoun = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días con todos ellos yo ".into(),
            sentence_after: " español.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_quantified_object_pronoun).is_ok());

        let pt_quantified_object_pronoun = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias com todas elas eu ".into(),
            sentence_after: " português.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&pt_quantified_object_pronoun).is_ok());

        // A singular subject pronoun after standalone `para todos` ("for everyone, she ...")
        // does not agree with plural `todos` and must remain the clause subject.
        let es_para_todos_ella = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("trabajar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días para todos ella ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_para_todos_ella).is_ok());

        // `con todos ellos` alone without a clause subject must NOT satisfy ThirdPlural.
        let es_quantified_pp_only = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPresenteIndicativo,
            person: PersonNumber::ThirdPlural,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos los días con todos ellos ".into(),
            sentence_after: " español.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&es_quantified_pp_only),
            Err(ContextVerificationError::MissingPersonCue {
                person: PersonNumber::ThirdPlural,
            })
        ));
    }

    #[test]
    fn disambiguates_morning_vs_tomorrow_and_rejects_conflicting_temporal_cues() {
        let v = verifier();

        // `Ayer por la mañana` means "yesterday morning" and must NOT pass as EsFuturoSimple.
        let yesterday_morning_future = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("estudiar").unwrap(),
            tense: TenseMood::EsFuturoSimple,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ayer por la mañana yo ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&yesterday_morning_future),
            Err(ContextVerificationError::ConflictingTenseCue {
                tense: TenseMood::EsFuturoSimple,
                ref cue,
            }) if cue == "ayer"
        ));

        // Even without `ayer`, `por la mañana` ("in the morning") is not a future cue.
        let morning_only_future = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("estudiar").unwrap(),
            tense: TenseMood::EsFuturoSimple,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Por la mañana yo ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&morning_only_future),
            Err(ContextVerificationError::MissingTenseCue {
                tense: TenseMood::EsFuturoSimple,
            })
        ));

        // Standalone `Mañana` ("tomorrow") IS a valid future cue, including `Mañana por la mañana`.
        let tomorrow_future = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("estudiar").unwrap(),
            tense: TenseMood::EsFuturoSimple,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Mañana por la mañana yo ".into(),
            sentence_after: " en casa.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&tomorrow_future).is_ok());

        // `Ayer` conflicts with European Spanish `Pretérito perfecto compuesto`.
        let ayer_perfecto = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("hablar").unwrap(),
            tense: TenseMood::EsPreteritoPerfectoCompuesto,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ayer hoy yo ".into(),
            sentence_after: " con mi madre.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&ayer_perfecto),
            Err(ContextVerificationError::ConflictingTenseCue {
                tense: TenseMood::EsPreteritoPerfectoCompuesto,
                ref cue,
            }) if cue == "ayer"
        ));

        // `Amanhã` conflicts with Portuguese `Pretérito perfeito simples`.
        let amanha_past = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPreteritoPerfeitoSimples,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ontem e amanhã eu ".into(),
            sentence_after: " com o professor.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&amanha_past),
            Err(ContextVerificationError::ConflictingTenseCue {
                tense: TenseMood::PtPreteritoPerfeitoSimples,
                ref cue,
            }) if cue == "amanhã"
        ));

        // Both deadline `para mañana` and standalone `mañana` / `amanhã` are valid in imperatives.
        let imperative_deadline = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("preparar").unwrap(),
            tense: TenseMood::EsImperativoAfirmativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A2,
            sentence_before: "Señor Martínez, por favor, ".into(),
            sentence_after: " los documentos para mañana.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&imperative_deadline).is_ok());

        let es_imperative_tomorrow = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("preparar").unwrap(),
            tense: TenseMood::EsImperativoAfirmativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A2,
            sentence_before: "Señor Martínez, por favor, ".into(),
            sentence_after: " los documentos mañana.".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&es_imperative_tomorrow).is_ok());

        let pt_imperative_tomorrow = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtImperativoAfirmativo,
            person: PersonNumber::SecondSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Ana, por favor, ".into(),
            sentence_after: " comigo amanhã!".into(),
            answer_override: None,
        };
        assert!(v.verify_one(&pt_imperative_tomorrow).is_ok());

        // Completed-past cues still conflict with imperatives.
        let es_imperative_past = ContextQuestionSpec {
            language: Language::SpanishEs,
            infinitive: Infinitive::new("preparar").unwrap(),
            tense: TenseMood::EsImperativoAfirmativo,
            person: PersonNumber::ThirdSingular,
            cefr_level: CefrLevel::A2,
            sentence_before: "Señor Martínez, por favor, ".into(),
            sentence_after: " los documentos ayer.".into(),
            answer_override: None,
        };
        assert!(matches!(
            v.verify_one(&es_imperative_past),
            Err(ContextVerificationError::ConflictingTenseCue {
                tense: TenseMood::EsImperativoAfirmativo,
                ref cue,
            }) if cue == "ayer"
        ));
    }

    #[test]
    fn context_pipeline_verifies_fixtures_and_imports_idempotently() {
        use crate::db::Database;

        let verbs = build_ground_truth();
        let fixture_json = r#"[
            {
                "language": "portuguese-pt",
                "infinitive": "pagar",
                "tense": "pt_preterito_perfeito_simples",
                "person": "first_singular",
                "cefr_level": "A1",
                "sentence_before": "Ontem no restaurante eu ",
                "sentence_after": " a conta do jantar.",
                "answer_override": null
            },
            {
                "language": "portuguese-pt",
                "infinitive": "levantar-se",
                "tense": "pt_presente_indicativo",
                "person": "first_plural",
                "cefr_level": "A1",
                "sentence_before": "Aos domingos nós nunca ",
                "sentence_after": " cedo.",
                "answer_override": "nos levantamos"
            },
            {
                "language": "spanish-es",
                "infinitive": "dormir",
                "tense": "es_estar_gerundio",
                "person": "third_singular",
                "cefr_level": "A1",
                "sentence_before": "Ahora mismo el bebé ",
                "sentence_after": " en su habitación.",
                "answer_override": null
            },
            {
                "language": "spanish-es",
                "infinitive": "escribir",
                "tense": "es_preterito_perfecto_compuesto",
                "person": "first_singular",
                "cefr_level": "A1",
                "sentence_before": "Hoy yo ",
                "sentence_after": " tres cartas a mis amigos.",
                "answer_override": null
            }
        ]"#;

        let verified = load_context_questions_from_str(fixture_json, &verbs)
            .expect("fixture context questions must pass all four verification stages");
        assert_eq!(verified.len(), 4);
        assert_eq!(verified[0].expected_answer.as_str(), "paguei");
        assert_eq!(verified[0].category, VerbCategory::RecurringIrregular);
        assert_eq!(verified[1].expected_answer.as_str(), "nos levantamos");
        assert_eq!(verified[2].expected_answer.as_str(), "está durmiendo");
        assert_eq!(verified[2].category, VerbCategory::RecurringIrregular);
        assert_eq!(verified[3].expected_answer.as_str(), "he escrito");
        assert_eq!(verified[3].category, VerbCategory::NonRecurringIrregular);

        let mut db = Database::open_in_memory().unwrap();
        db.seed_ground_truth(&verbs).unwrap();
        let first = db.seed_context_questions(&verified).unwrap();
        let second = db.seed_context_questions(&verified).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.with_context_questions, verified.len());
        assert!(db.foreign_key_check_ok().unwrap());
        db.verify_domain_integrity().unwrap();
    }

    #[test]
    fn rejects_duplicate_context_questions() {
        let verbs = build_ground_truth();
        let verifier = ContextVerifier::new(&verbs);
        let q = ContextQuestionSpec {
            language: Language::PortuguesePt,
            infinitive: Infinitive::new("falar").unwrap(),
            tense: TenseMood::PtPresenteIndicativo,
            person: PersonNumber::FirstSingular,
            cefr_level: CefrLevel::A1,
            sentence_before: "Todos os dias eu ".into(),
            sentence_after: " português.".into(),
            answer_override: None,
        };
        assert!(matches!(
            verifier.verify_all(&[q.clone(), q]),
            Err(ContextVerificationError::DuplicateQuestion { .. })
        ));
    }
}
