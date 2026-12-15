use crate::domain::{
    CefrLevel, ConjugatedForm, Infinitive, Language, PersonNumber, StemGroup, TenseMood,
    VerbCategory,
};
use crate::morphology::{GeneratedConjugation, GeneratedVerb, replace_last};

/// Irregular paradigm overrides for European Portuguese (`pt-PT`, AO90).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PtPattern {
    /// Strictly regular `-ar`, `-er`, or `-ir` (including automatic orthographic
    /// adjustments `-gar`, `-car`, `-çar`, `-cer`, `-ger`, `-gir`, `-guir`).
    Regular,
    /// `-ir` verb with `e -> i` in 1sg present and imperative `você`/`vocês`
    /// (for example, `preferir`, `sentir`, `mentir`, `servir`, `vestir`,
    /// `repetir`, `seguir`, `conseguir`, `divertir`, `sugerir`).
    IrEtoI,
    /// `-ir` verb with `o -> u` in 1sg present and imperative `você`/`vocês`
    /// (for example, `dormir`, `cobrir`, `descobrir`, `tossir`).
    IrOtoU,
    /// `-ir` verb with `u -> o` in 2sg/3sg/3pl present and `tu` imperative
    /// (for example, `subir`, `fugir`, `consumir`).
    IrUtoO,
    /// `-ear` verb adding `i` in rhizotonic forms (`passear -> passeio`).
    Ear,
    /// `-iar` MARIO verb (`odiar -> odeio`).
    IarToEio,
    /// `-air` verb (`sair`, `cair`, `atrair`).
    Air,
    /// `-uzir` verb dropping `-e` in 3sg present and `tu` imperative (`conduzir -> conduz`).
    Uzir,
    /// `-uir` verb (not `-guir`) with hiatus `í` (`incluir -> incluí`, `construir`).
    Uir,
    /// `-uir` verb with `u -> ó` in 2sg/3sg present (`construir -> constróis, constrói`).
    UirToOi,
    /// Verb with bespoke irregular forms (`ser`, `estar`, `ter`, etc.).
    Irregular(&'static str),
}

/// Specification for generating one European Portuguese verb.
#[derive(Debug, Clone, Copy)]
pub struct PtVerbSpec {
    pub infinitive: &'static str,
    pub cefr_level: CefrLevel,
    pub is_reflexive: bool,
    pub is_impersonal: bool,
    pub pattern: PtPattern,
}

/// Computes the strictly regular AO90 European Portuguese form (without
/// orthographic or stem-change adjustments) for a non-reflexive base infinitive.
pub fn regular_form(
    base_infinitive: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
) -> Option<String> {
    let suffix = match stem_group {
        StemGroup::Ar => "ar",
        StemGroup::Er => "er",
        StemGroup::Ir => "ir",
    };
    let stem = base_infinitive.strip_suffix(suffix)?;
    let ending = match (stem_group, tense, person) {
        (StemGroup::Ar, TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Ar, TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => "as",
        (StemGroup::Ar, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Ar, TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural) => "amos",
        (StemGroup::Ar, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => "am",
        (StemGroup::Ar, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstSingular) => "ei",
        (StemGroup::Ar, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::SecondSingular) => {
            "aste"
        },
        (StemGroup::Ar, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdSingular) => "ou",
        (StemGroup::Ar, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstPlural) => "ámos",
        (StemGroup::Ar, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdPlural) => "aram",
        (StemGroup::Ar, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstSingular) => "ava",
        (StemGroup::Ar, TenseMood::PtPreteritoImperfeito, PersonNumber::SecondSingular) => "avas",
        (StemGroup::Ar, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdSingular) => "ava",
        (StemGroup::Ar, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstPlural) => "ávamos",
        (StemGroup::Ar, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdPlural) => "avam",
        (StemGroup::Ar, TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => "a",
        (StemGroup::Ar, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Ar, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdPlural) => "em",
        (StemGroup::Ar, TenseMood::PtFuturoIndicativo, PersonNumber::FirstSingular) => "arei",
        (StemGroup::Ar, TenseMood::PtFuturoIndicativo, PersonNumber::SecondSingular) => "arás",
        (StemGroup::Ar, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdSingular) => "ará",
        (StemGroup::Ar, TenseMood::PtFuturoIndicativo, PersonNumber::FirstPlural) => "aremos",
        (StemGroup::Ar, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdPlural) => "arão",

        (StemGroup::Er, TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Er, TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => "es",
        (StemGroup::Er, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Er, TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural) => "emos",
        (StemGroup::Er, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => "em",
        (StemGroup::Er, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstSingular) => "i",
        (StemGroup::Er, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::SecondSingular) => {
            "este"
        },
        (StemGroup::Er, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdSingular) => "eu",
        (StemGroup::Er, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstPlural) => "emos",
        (StemGroup::Er, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdPlural) => "eram",
        (StemGroup::Er, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstSingular) => "ia",
        (StemGroup::Er, TenseMood::PtPreteritoImperfeito, PersonNumber::SecondSingular) => "ias",
        (StemGroup::Er, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdSingular) => "ia",
        (StemGroup::Er, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstPlural) => "íamos",
        (StemGroup::Er, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdPlural) => "iam",
        (StemGroup::Er, TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => "e",
        (StemGroup::Er, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Er, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdPlural) => "am",
        (StemGroup::Er, TenseMood::PtFuturoIndicativo, PersonNumber::FirstSingular) => "erei",
        (StemGroup::Er, TenseMood::PtFuturoIndicativo, PersonNumber::SecondSingular) => "erás",
        (StemGroup::Er, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdSingular) => "erá",
        (StemGroup::Er, TenseMood::PtFuturoIndicativo, PersonNumber::FirstPlural) => "eremos",
        (StemGroup::Er, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdPlural) => "erão",

        (StemGroup::Ir, TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Ir, TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => "es",
        (StemGroup::Ir, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Ir, TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural) => "imos",
        (StemGroup::Ir, TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => "em",
        (StemGroup::Ir, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstSingular) => "i",
        (StemGroup::Ir, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::SecondSingular) => {
            "iste"
        },
        (StemGroup::Ir, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdSingular) => "iu",
        (StemGroup::Ir, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstPlural) => "imos",
        (StemGroup::Ir, TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdPlural) => "iram",
        (StemGroup::Ir, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstSingular) => "ia",
        (StemGroup::Ir, TenseMood::PtPreteritoImperfeito, PersonNumber::SecondSingular) => "ias",
        (StemGroup::Ir, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdSingular) => "ia",
        (StemGroup::Ir, TenseMood::PtPreteritoImperfeito, PersonNumber::FirstPlural) => "íamos",
        (StemGroup::Ir, TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdPlural) => "iam",
        (StemGroup::Ir, TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => "e",
        (StemGroup::Ir, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Ir, TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdPlural) => "am",
        (StemGroup::Ir, TenseMood::PtFuturoIndicativo, PersonNumber::FirstSingular) => "irei",
        (StemGroup::Ir, TenseMood::PtFuturoIndicativo, PersonNumber::SecondSingular) => "irás",
        (StemGroup::Ir, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdSingular) => "irá",
        (StemGroup::Ir, TenseMood::PtFuturoIndicativo, PersonNumber::FirstPlural) => "iremos",
        (StemGroup::Ir, TenseMood::PtFuturoIndicativo, PersonNumber::ThirdPlural) => "irão",

        _ => return None,
    };
    Some(format!("{stem}{ending}"))
}

fn apply_pt_orthography(stem: &str, stem_group: StemGroup, ending: &str) -> String {
    let starts_e = ending.starts_with('e') || ending.starts_with('é');
    let starts_ao = ending.starts_with('a') || ending.starts_with('o');
    let adjusted_stem = match stem_group {
        StemGroup::Ar if starts_e => {
            if let Some(prefix) = stem.strip_suffix('g') {
                format!("{prefix}gu")
            } else if let Some(prefix) = stem.strip_suffix('c') {
                format!("{prefix}qu")
            } else if let Some(prefix) = stem.strip_suffix('ç') {
                format!("{prefix}c")
            } else {
                stem.to_owned()
            }
        },
        StemGroup::Er if starts_ao => {
            if let Some(prefix) = stem.strip_suffix('c') {
                format!("{prefix}ç")
            } else if let Some(prefix) = stem.strip_suffix('g') {
                format!("{prefix}j")
            } else {
                stem.to_owned()
            }
        },
        StemGroup::Ir if starts_ao => {
            if let Some(prefix) = stem.strip_suffix("gu") {
                format!("{prefix}g")
            } else if let Some(prefix) = stem.strip_suffix('g') {
                format!("{prefix}j")
            } else {
                stem.to_owned()
            }
        },
        _ => stem.to_owned(),
    };
    format!("{adjusted_stem}{ending}")
}

/// Deterministic slot-level regularity classifier for European Portuguese.
///
/// Evaluates `base_form` (without reflexive clitic) against regular endings
/// and the catalog of recurring Portuguese orthographic and stem-change rules.
pub fn classify_slot(
    base_infinitive: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
    base_form: &str,
) -> VerbCategory {
    let Some(regular) = regular_form(base_infinitive, stem_group, tense, person) else {
        return VerbCategory::NonRecurringIrregular;
    };
    if base_form == regular {
        return stem_group.regular_category();
    }
    if is_recurring_irregular(base_infinitive, stem_group, tense, person, base_form) {
        VerbCategory::RecurringIrregular
    } else {
        VerbCategory::NonRecurringIrregular
    }
}

fn is_recurring_irregular(
    base_infinitive: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
    base_form: &str,
) -> bool {
    let suffix = match stem_group {
        StemGroup::Ar => "ar",
        StemGroup::Er => "er",
        StemGroup::Ir => "ir",
    };
    let Some(stem) = base_infinitive.strip_suffix(suffix) else {
        return false;
    };
    let Some(regular) = regular_form(base_infinitive, stem_group, tense, person) else {
        return false;
    };
    let ending = &regular[stem.len()..];

    // Rule PT-1: Pure orthographic consonant adjustment (-gar, -car, -çar, -cer, -ger, -gir, -guir).
    if apply_pt_orthography(stem, stem_group, ending) == base_form {
        return true;
    }

    // Rule PT-2: -ir stem-vowel alternations (e->i, o->u in 1sg pres / imp você(s); u->o in 2sg/3sg/3pl pres / imp tu).
    if stem_group == StemGroup::Ir {
        let is_e_i_or_o_u_slot = matches!(
            (tense, person),
            (TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular)
                | (
                    TenseMood::PtImperativoAfirmativo,
                    PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
                )
        );
        if is_e_i_or_o_u_slot {
            if let Some(raised) = replace_last(stem, "e", "i")
                && apply_pt_orthography(&raised, stem_group, ending) == base_form
            {
                return true;
            }
            if let Some(raised) = replace_last(stem, "o", "u")
                && apply_pt_orthography(&raised, stem_group, ending) == base_form
            {
                return true;
            }
        }
        let is_u_o_slot = matches!(
            (tense, person),
            (
                TenseMood::PtPresenteIndicativo,
                PersonNumber::SecondSingular
                    | PersonNumber::ThirdSingular
                    | PersonNumber::ThirdPlural
            ) | (
                TenseMood::PtImperativoAfirmativo,
                PersonNumber::SecondSingular
            )
        );
        if is_u_o_slot
            && let Some(lowered) = replace_last(stem, "u", "o")
            && apply_pt_orthography(&lowered, stem_group, ending) == base_form
        {
            return true;
        }
    }

    // Rule PT-3: -ear verbs (-e- -> -ei- in rhizotonic forms) and MARIO -iar verbs (-i- -> -ei-).
    if stem_group == StemGroup::Ar {
        let is_rhizotonic = matches!(
            (tense, person),
            (
                TenseMood::PtPresenteIndicativo,
                PersonNumber::FirstSingular
                    | PersonNumber::SecondSingular
                    | PersonNumber::ThirdSingular
                    | PersonNumber::ThirdPlural
            ) | (TenseMood::PtImperativoAfirmativo, _)
        );
        if is_rhizotonic {
            if let Some(prefix) = stem.strip_suffix('e')
                && format!("{prefix}ei{ending}") == base_form
            {
                return true;
            }
            if let Some(prefix) = stem.strip_suffix('i')
                && format!("{prefix}ei{ending}") == base_form
            {
                return true;
            }
        }
    }

    // Rule PT-4: -air verbs (sair, cair, atrair).
    if base_infinitive.ends_with("air") {
        let candidate = conjugate_air(stem, tense, person);
        if candidate.as_deref() == Some(base_form) {
            return true;
        }
    }

    // Rule PT-5: -uzir verbs drop -e in 3sg present and tu imperative.
    if base_infinitive.ends_with("uzir")
        && matches!(
            (tense, person),
            (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular)
                | (
                    TenseMood::PtImperativoAfirmativo,
                    PersonNumber::SecondSingular
                )
        )
        && base_form == stem
    {
        return true;
    }

    // Rule PT-6: -uir verbs (not -guir): hiatus í and optional u->ó.
    if base_infinitive.ends_with("uir") && !base_infinitive.ends_with("guir") {
        if conjugate_uir(stem, false, tense, person).as_deref() == Some(base_form) {
            return true;
        }
        if conjugate_uir(stem, true, tense, person).as_deref() == Some(base_form) {
            return true;
        }
    }

    false
}

fn conjugate_air(stem: &str, tense: TenseMood, person: PersonNumber) -> Option<String> {
    let ending = match (tense, person) {
        (TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular) => "io",
        (TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => "is",
        (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular) => "i",
        (TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural) => "ímos",
        (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => "em",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstSingular) => "í",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::SecondSingular) => "íste",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdSingular) => "iu",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstPlural) => "ímos",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdPlural) => "íram",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::FirstSingular) => "ía",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::SecondSingular) => "ías",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdSingular) => "ía",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::FirstPlural) => "íamos",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdPlural) => "íam",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => "i",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdSingular) => "ia",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdPlural) => "iam",
        (TenseMood::PtFuturoIndicativo, PersonNumber::FirstSingular) => "irei",
        (TenseMood::PtFuturoIndicativo, PersonNumber::SecondSingular) => "irás",
        (TenseMood::PtFuturoIndicativo, PersonNumber::ThirdSingular) => "irá",
        (TenseMood::PtFuturoIndicativo, PersonNumber::FirstPlural) => "iremos",
        (TenseMood::PtFuturoIndicativo, PersonNumber::ThirdPlural) => "irão",
        _ => return None,
    };
    Some(format!("{stem}{ending}"))
}

fn conjugate_uir(
    stem: &str,
    u_to_oi: bool,
    tense: TenseMood,
    person: PersonNumber,
) -> Option<String> {
    if u_to_oi {
        let prefix = stem.strip_suffix('u')?;
        match (tense, person) {
            (TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => {
                return Some(format!("{prefix}óis"));
            },
            (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular)
            | (TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => {
                return Some(format!("{prefix}ói"));
            },
            (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => {
                return Some(format!("{prefix}oem"));
            },
            _ => {},
        }
    }
    let ending = match (tense, person) {
        (TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (TenseMood::PtPresenteIndicativo, PersonNumber::SecondSingular) => "is",
        (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular) => "i",
        (TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural) => "ímos",
        (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdPlural) => "em",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstSingular) => "í",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::SecondSingular) => "íste",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdSingular) => "iu",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::FirstPlural) => "ímos",
        (TenseMood::PtPreteritoPerfeitoSimples, PersonNumber::ThirdPlural) => "íram",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::FirstSingular) => "ía",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::SecondSingular) => "ías",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdSingular) => "ía",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::FirstPlural) => "íamos",
        (TenseMood::PtPreteritoImperfeito, PersonNumber::ThirdPlural) => "íam",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::SecondSingular) => "i",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdSingular) => "a",
        (TenseMood::PtImperativoAfirmativo, PersonNumber::ThirdPlural) => "am",
        (TenseMood::PtFuturoIndicativo, PersonNumber::FirstSingular) => "irei",
        (TenseMood::PtFuturoIndicativo, PersonNumber::SecondSingular) => "irás",
        (TenseMood::PtFuturoIndicativo, PersonNumber::ThirdSingular) => "irá",
        (TenseMood::PtFuturoIndicativo, PersonNumber::FirstPlural) => "iremos",
        (TenseMood::PtFuturoIndicativo, PersonNumber::ThirdPlural) => "irão",
        _ => return None,
    };
    Some(format!("{stem}{ending}"))
}

fn attach_pt_enclitic(base_form: &str, person: PersonNumber) -> String {
    match person {
        PersonNumber::FirstSingular => format!("{base_form}-me"),
        PersonNumber::SecondSingular => format!("{base_form}-te"),
        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural => format!("{base_form}-se"),
        PersonNumber::FirstPlural => {
            let trimmed = base_form.strip_suffix('s').unwrap_or(base_form);
            format!("{trimmed}-nos")
        },
    }
}

fn stem_group_of(base_infinitive: &str) -> StemGroup {
    if base_infinitive.ends_with("ar") {
        StemGroup::Ar
    } else if base_infinitive.ends_with("ir") {
        StemGroup::Ir
    } else {
        // Covers `-er` and `pôr` (historically 2nd conjugation).
        StemGroup::Er
    }
}

fn conjugate_base(
    base_infinitive: &str,
    stem_group: StemGroup,
    pattern: PtPattern,
    tense: TenseMood,
    person: PersonNumber,
) -> String {
    if let PtPattern::Irregular(key) = pattern
        && let Some(form) = irregular_override(key, tense, person)
    {
        return form.to_owned();
    }

    let suffix = match stem_group {
        StemGroup::Ar => "ar",
        StemGroup::Er => "er",
        StemGroup::Ir => "ir",
    };
    let stem = base_infinitive
        .strip_suffix(suffix)
        .expect("non-irregular verb must end in ar/er/ir");
    let regular = regular_form(base_infinitive, stem_group, tense, person)
        .expect("valid Portuguese tense-person");
    let ending = &regular[stem.len()..];

    match pattern {
        PtPattern::Regular | PtPattern::Irregular(_) => {
            apply_pt_orthography(stem, stem_group, ending)
        },
        PtPattern::IrEtoI => {
            let mut s = stem.to_owned();
            if matches!(
                (tense, person),
                (TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular)
                    | (
                        TenseMood::PtImperativoAfirmativo,
                        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
                    )
            ) {
                s = replace_last(stem, "e", "i").expect("IrEtoI stem must contain e");
            }
            apply_pt_orthography(&s, stem_group, ending)
        },
        PtPattern::IrOtoU => {
            let mut s = stem.to_owned();
            if matches!(
                (tense, person),
                (TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular)
                    | (
                        TenseMood::PtImperativoAfirmativo,
                        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
                    )
            ) {
                s = replace_last(stem, "o", "u").expect("IrOtoU stem must contain o");
            }
            apply_pt_orthography(&s, stem_group, ending)
        },
        PtPattern::IrUtoO => {
            let mut s = stem.to_owned();
            if matches!(
                (tense, person),
                (
                    TenseMood::PtPresenteIndicativo,
                    PersonNumber::SecondSingular
                        | PersonNumber::ThirdSingular
                        | PersonNumber::ThirdPlural
                ) | (
                    TenseMood::PtImperativoAfirmativo,
                    PersonNumber::SecondSingular
                )
            ) {
                s = replace_last(stem, "u", "o").expect("IrUtoO stem must contain u");
            }
            apply_pt_orthography(&s, stem_group, ending)
        },
        PtPattern::Ear => {
            let is_rhizotonic = matches!(
                (tense, person),
                (
                    TenseMood::PtPresenteIndicativo,
                    PersonNumber::FirstSingular
                        | PersonNumber::SecondSingular
                        | PersonNumber::ThirdSingular
                        | PersonNumber::ThirdPlural
                ) | (TenseMood::PtImperativoAfirmativo, _)
            );
            if is_rhizotonic {
                let prefix = stem.strip_suffix('e').expect("Ear stem ends in e");
                format!("{prefix}ei{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
        PtPattern::IarToEio => {
            let is_rhizotonic = matches!(
                (tense, person),
                (
                    TenseMood::PtPresenteIndicativo,
                    PersonNumber::FirstSingular
                        | PersonNumber::SecondSingular
                        | PersonNumber::ThirdSingular
                        | PersonNumber::ThirdPlural
                ) | (TenseMood::PtImperativoAfirmativo, _)
            );
            if is_rhizotonic {
                let prefix = stem.strip_suffix('i').expect("IarToEio stem ends in i");
                format!("{prefix}ei{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
        PtPattern::Air => conjugate_air(stem, tense, person).expect("valid Air slot"),
        PtPattern::Uzir => {
            if matches!(
                (tense, person),
                (TenseMood::PtPresenteIndicativo, PersonNumber::ThirdSingular)
                    | (
                        TenseMood::PtImperativoAfirmativo,
                        PersonNumber::SecondSingular
                    )
            ) {
                stem.to_owned()
            } else {
                format!("{stem}{ending}")
            }
        },
        PtPattern::Uir => conjugate_uir(stem, false, tense, person).expect("valid Uir slot"),
        PtPattern::UirToOi => conjugate_uir(stem, true, tense, person).expect("valid UirToOi slot"),
    }
}

fn irregular_override(key: &str, tense: TenseMood, person: PersonNumber) -> Option<&'static str> {
    use PersonNumber::*;
    use TenseMood::*;
    match (key, tense, person) {
        ("ser", PtPresenteIndicativo, FirstSingular) => Some("sou"),
        ("ser", PtPresenteIndicativo, SecondSingular) => Some("és"),
        ("ser", PtPresenteIndicativo, ThirdSingular) => Some("é"),
        ("ser", PtPresenteIndicativo, FirstPlural) => Some("somos"),
        ("ser", PtPresenteIndicativo, ThirdPlural) => Some("são"),
        ("ser", PtPreteritoPerfeitoSimples, FirstSingular) => Some("fui"),
        ("ser", PtPreteritoPerfeitoSimples, SecondSingular) => Some("foste"),
        ("ser", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("foi"),
        ("ser", PtPreteritoPerfeitoSimples, FirstPlural) => Some("fomos"),
        ("ser", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("foram"),
        ("ser", PtPreteritoImperfeito, FirstSingular) => Some("era"),
        ("ser", PtPreteritoImperfeito, SecondSingular) => Some("eras"),
        ("ser", PtPreteritoImperfeito, ThirdSingular) => Some("era"),
        ("ser", PtPreteritoImperfeito, FirstPlural) => Some("éramos"),
        ("ser", PtPreteritoImperfeito, ThirdPlural) => Some("eram"),
        ("ser", PtImperativoAfirmativo, SecondSingular) => Some("sê"),
        ("ser", PtImperativoAfirmativo, ThirdSingular) => Some("seja"),
        ("ser", PtImperativoAfirmativo, ThirdPlural) => Some("sejam"),

        ("estar", PtPresenteIndicativo, FirstSingular) => Some("estou"),
        ("estar", PtPresenteIndicativo, SecondSingular) => Some("estás"),
        ("estar", PtPresenteIndicativo, ThirdSingular) => Some("está"),
        ("estar", PtPresenteIndicativo, FirstPlural) => Some("estamos"),
        ("estar", PtPresenteIndicativo, ThirdPlural) => Some("estão"),
        ("estar", PtPreteritoPerfeitoSimples, FirstSingular) => Some("estive"),
        ("estar", PtPreteritoPerfeitoSimples, SecondSingular) => Some("estiveste"),
        ("estar", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("esteve"),
        ("estar", PtPreteritoPerfeitoSimples, FirstPlural) => Some("estivemos"),
        ("estar", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("estiveram"),
        ("estar", PtImperativoAfirmativo, SecondSingular) => Some("está"),
        ("estar", PtImperativoAfirmativo, ThirdSingular) => Some("esteja"),
        ("estar", PtImperativoAfirmativo, ThirdPlural) => Some("estejam"),

        ("ter", PtPresenteIndicativo, FirstSingular) => Some("tenho"),
        ("ter", PtPresenteIndicativo, SecondSingular) => Some("tens"),
        ("ter", PtPresenteIndicativo, ThirdSingular) => Some("tem"),
        ("ter", PtPresenteIndicativo, FirstPlural) => Some("temos"),
        ("ter", PtPresenteIndicativo, ThirdPlural) => Some("têm"),
        ("ter", PtPreteritoPerfeitoSimples, FirstSingular) => Some("tive"),
        ("ter", PtPreteritoPerfeitoSimples, SecondSingular) => Some("tiveste"),
        ("ter", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("teve"),
        ("ter", PtPreteritoPerfeitoSimples, FirstPlural) => Some("tivemos"),
        ("ter", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("tiveram"),
        ("ter", PtPreteritoImperfeito, FirstSingular) => Some("tinha"),
        ("ter", PtPreteritoImperfeito, SecondSingular) => Some("tinhas"),
        ("ter", PtPreteritoImperfeito, ThirdSingular) => Some("tinha"),
        ("ter", PtPreteritoImperfeito, FirstPlural) => Some("tínhamos"),
        ("ter", PtPreteritoImperfeito, ThirdPlural) => Some("tinham"),
        ("ter", PtImperativoAfirmativo, SecondSingular) => Some("tem"),
        ("ter", PtImperativoAfirmativo, ThirdSingular) => Some("tenha"),
        ("ter", PtImperativoAfirmativo, ThirdPlural) => Some("tenham"),

        ("ir", PtPresenteIndicativo, FirstSingular) => Some("vou"),
        ("ir", PtPresenteIndicativo, SecondSingular) => Some("vais"),
        ("ir", PtPresenteIndicativo, ThirdSingular) => Some("vai"),
        ("ir", PtPresenteIndicativo, FirstPlural) => Some("vamos"),
        ("ir", PtPresenteIndicativo, ThirdPlural) => Some("vão"),
        ("ir", PtPreteritoPerfeitoSimples, FirstSingular) => Some("fui"),
        ("ir", PtPreteritoPerfeitoSimples, SecondSingular) => Some("foste"),
        ("ir", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("foi"),
        ("ir", PtPreteritoPerfeitoSimples, FirstPlural) => Some("fomos"),
        ("ir", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("foram"),
        ("ir", PtImperativoAfirmativo, SecondSingular) => Some("vai"),
        ("ir", PtImperativoAfirmativo, ThirdSingular) => Some("vá"),
        ("ir", PtImperativoAfirmativo, ThirdPlural) => Some("vão"),

        ("vir", PtPresenteIndicativo, FirstSingular) => Some("venho"),
        ("vir", PtPresenteIndicativo, SecondSingular) => Some("vens"),
        ("vir", PtPresenteIndicativo, ThirdSingular) => Some("vem"),
        ("vir", PtPresenteIndicativo, FirstPlural) => Some("vimos"),
        ("vir", PtPresenteIndicativo, ThirdPlural) => Some("vêm"),
        ("vir", PtPreteritoPerfeitoSimples, FirstSingular) => Some("vim"),
        ("vir", PtPreteritoPerfeitoSimples, SecondSingular) => Some("vieste"),
        ("vir", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("veio"),
        ("vir", PtPreteritoPerfeitoSimples, FirstPlural) => Some("viemos"),
        ("vir", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("vieram"),
        ("vir", PtPreteritoImperfeito, FirstSingular) => Some("vinha"),
        ("vir", PtPreteritoImperfeito, SecondSingular) => Some("vinhas"),
        ("vir", PtPreteritoImperfeito, ThirdSingular) => Some("vinha"),
        ("vir", PtPreteritoImperfeito, FirstPlural) => Some("vínhamos"),
        ("vir", PtPreteritoImperfeito, ThirdPlural) => Some("vinham"),
        ("vir", PtImperativoAfirmativo, SecondSingular) => Some("vem"),
        ("vir", PtImperativoAfirmativo, ThirdSingular) => Some("venha"),
        ("vir", PtImperativoAfirmativo, ThirdPlural) => Some("venham"),

        ("ver", PtPresenteIndicativo, FirstSingular) => Some("vejo"),
        ("ver", PtPresenteIndicativo, SecondSingular) => Some("vês"),
        ("ver", PtPresenteIndicativo, ThirdSingular) => Some("vê"),
        ("ver", PtPresenteIndicativo, FirstPlural) => Some("vemos"),
        ("ver", PtPresenteIndicativo, ThirdPlural) => Some("veem"),
        ("ver", PtPreteritoPerfeitoSimples, FirstSingular) => Some("vi"),
        ("ver", PtPreteritoPerfeitoSimples, SecondSingular) => Some("viste"),
        ("ver", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("viu"),
        ("ver", PtPreteritoPerfeitoSimples, FirstPlural) => Some("vimos"),
        ("ver", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("viram"),
        ("ver", PtImperativoAfirmativo, SecondSingular) => Some("vê"),
        ("ver", PtImperativoAfirmativo, ThirdSingular) => Some("veja"),
        ("ver", PtImperativoAfirmativo, ThirdPlural) => Some("vejam"),

        ("dar", PtPresenteIndicativo, FirstSingular) => Some("dou"),
        ("dar", PtPresenteIndicativo, SecondSingular) => Some("dás"),
        ("dar", PtPresenteIndicativo, ThirdSingular) => Some("dá"),
        ("dar", PtPresenteIndicativo, FirstPlural) => Some("damos"),
        ("dar", PtPresenteIndicativo, ThirdPlural) => Some("dão"),
        ("dar", PtPreteritoPerfeitoSimples, FirstSingular) => Some("dei"),
        ("dar", PtPreteritoPerfeitoSimples, SecondSingular) => Some("deste"),
        ("dar", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("deu"),
        ("dar", PtPreteritoPerfeitoSimples, FirstPlural) => Some("demos"),
        ("dar", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("deram"),
        ("dar", PtImperativoAfirmativo, SecondSingular) => Some("dá"),
        ("dar", PtImperativoAfirmativo, ThirdSingular) => Some("dê"),
        ("dar", PtImperativoAfirmativo, ThirdPlural) => Some("deem"),

        ("pôr", PtPresenteIndicativo, FirstSingular) => Some("ponho"),
        ("pôr", PtPresenteIndicativo, SecondSingular) => Some("pões"),
        ("pôr", PtPresenteIndicativo, ThirdSingular) => Some("põe"),
        ("pôr", PtPresenteIndicativo, FirstPlural) => Some("pomos"),
        ("pôr", PtPresenteIndicativo, ThirdPlural) => Some("põem"),
        ("pôr", PtPreteritoPerfeitoSimples, FirstSingular) => Some("pus"),
        ("pôr", PtPreteritoPerfeitoSimples, SecondSingular) => Some("puseste"),
        ("pôr", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("pôs"),
        ("pôr", PtPreteritoPerfeitoSimples, FirstPlural) => Some("pusemos"),
        ("pôr", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("puseram"),
        ("pôr", PtPreteritoImperfeito, FirstSingular) => Some("punha"),
        ("pôr", PtPreteritoImperfeito, SecondSingular) => Some("punhas"),
        ("pôr", PtPreteritoImperfeito, ThirdSingular) => Some("punha"),
        ("pôr", PtPreteritoImperfeito, FirstPlural) => Some("púnhamos"),
        ("pôr", PtPreteritoImperfeito, ThirdPlural) => Some("punham"),
        ("pôr", PtImperativoAfirmativo, SecondSingular) => Some("põe"),
        ("pôr", PtImperativoAfirmativo, ThirdSingular) => Some("ponha"),
        ("pôr", PtImperativoAfirmativo, ThirdPlural) => Some("ponham"),
        ("pôr", PtFuturoIndicativo, FirstSingular) => Some("porei"),
        ("pôr", PtFuturoIndicativo, SecondSingular) => Some("porás"),
        ("pôr", PtFuturoIndicativo, ThirdSingular) => Some("porá"),
        ("pôr", PtFuturoIndicativo, FirstPlural) => Some("poremos"),
        ("pôr", PtFuturoIndicativo, ThirdPlural) => Some("porão"),

        ("fazer", PtPresenteIndicativo, FirstSingular) => Some("faço"),
        ("fazer", PtPresenteIndicativo, ThirdSingular) => Some("faz"),
        ("fazer", PtPreteritoPerfeitoSimples, FirstSingular) => Some("fiz"),
        ("fazer", PtPreteritoPerfeitoSimples, SecondSingular) => Some("fizeste"),
        ("fazer", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("fez"),
        ("fazer", PtPreteritoPerfeitoSimples, FirstPlural) => Some("fizemos"),
        ("fazer", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("fizeram"),
        ("fazer", PtImperativoAfirmativo, SecondSingular) => Some("faz"),
        ("fazer", PtImperativoAfirmativo, ThirdSingular) => Some("faça"),
        ("fazer", PtImperativoAfirmativo, ThirdPlural) => Some("façam"),
        ("fazer", PtFuturoIndicativo, FirstSingular) => Some("farei"),
        ("fazer", PtFuturoIndicativo, SecondSingular) => Some("farás"),
        ("fazer", PtFuturoIndicativo, ThirdSingular) => Some("fará"),
        ("fazer", PtFuturoIndicativo, FirstPlural) => Some("faremos"),
        ("fazer", PtFuturoIndicativo, ThirdPlural) => Some("farão"),

        ("dizer", PtPresenteIndicativo, FirstSingular) => Some("digo"),
        ("dizer", PtPresenteIndicativo, ThirdSingular) => Some("diz"),
        ("dizer", PtPreteritoPerfeitoSimples, FirstSingular) => Some("disse"),
        ("dizer", PtPreteritoPerfeitoSimples, SecondSingular) => Some("disseste"),
        ("dizer", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("disse"),
        ("dizer", PtPreteritoPerfeitoSimples, FirstPlural) => Some("dissemos"),
        ("dizer", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("disseram"),
        ("dizer", PtImperativoAfirmativo, SecondSingular) => Some("diz"),
        ("dizer", PtImperativoAfirmativo, ThirdSingular) => Some("diga"),
        ("dizer", PtImperativoAfirmativo, ThirdPlural) => Some("digam"),
        ("dizer", PtFuturoIndicativo, FirstSingular) => Some("direi"),
        ("dizer", PtFuturoIndicativo, SecondSingular) => Some("dirás"),
        ("dizer", PtFuturoIndicativo, ThirdSingular) => Some("dirá"),
        ("dizer", PtFuturoIndicativo, FirstPlural) => Some("diremos"),
        ("dizer", PtFuturoIndicativo, ThirdPlural) => Some("dirão"),

        ("trazer", PtPresenteIndicativo, FirstSingular) => Some("trago"),
        ("trazer", PtPresenteIndicativo, ThirdSingular) => Some("traz"),
        ("trazer", PtPreteritoPerfeitoSimples, FirstSingular) => Some("trouxe"),
        ("trazer", PtPreteritoPerfeitoSimples, SecondSingular) => Some("trouxeste"),
        ("trazer", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("trouxe"),
        ("trazer", PtPreteritoPerfeitoSimples, FirstPlural) => Some("trouxemos"),
        ("trazer", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("trouxeram"),
        ("trazer", PtImperativoAfirmativo, SecondSingular) => Some("traz"),
        ("trazer", PtImperativoAfirmativo, ThirdSingular) => Some("traga"),
        ("trazer", PtImperativoAfirmativo, ThirdPlural) => Some("tragam"),
        ("trazer", PtFuturoIndicativo, FirstSingular) => Some("trarei"),
        ("trazer", PtFuturoIndicativo, SecondSingular) => Some("trarás"),
        ("trazer", PtFuturoIndicativo, ThirdSingular) => Some("trará"),
        ("trazer", PtFuturoIndicativo, FirstPlural) => Some("traremos"),
        ("trazer", PtFuturoIndicativo, ThirdPlural) => Some("trarão"),

        ("saber", PtPresenteIndicativo, FirstSingular) => Some("sei"),
        ("saber", PtPreteritoPerfeitoSimples, FirstSingular) => Some("soube"),
        ("saber", PtPreteritoPerfeitoSimples, SecondSingular) => Some("soubeste"),
        ("saber", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("soube"),
        ("saber", PtPreteritoPerfeitoSimples, FirstPlural) => Some("soubemos"),
        ("saber", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("souberam"),
        ("saber", PtImperativoAfirmativo, ThirdSingular) => Some("saiba"),
        ("saber", PtImperativoAfirmativo, ThirdPlural) => Some("saibam"),

        ("poder", PtPresenteIndicativo, FirstSingular) => Some("posso"),
        ("poder", PtPreteritoPerfeitoSimples, FirstSingular) => Some("pude"),
        ("poder", PtPreteritoPerfeitoSimples, SecondSingular) => Some("pudeste"),
        ("poder", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("pôde"),
        ("poder", PtPreteritoPerfeitoSimples, FirstPlural) => Some("pudemos"),
        ("poder", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("puderam"),
        ("poder", PtImperativoAfirmativo, ThirdSingular) => Some("possa"),
        ("poder", PtImperativoAfirmativo, ThirdPlural) => Some("possam"),

        ("querer", PtPresenteIndicativo, ThirdSingular) => Some("quer"),
        ("querer", PtPreteritoPerfeitoSimples, FirstSingular) => Some("quis"),
        ("querer", PtPreteritoPerfeitoSimples, SecondSingular) => Some("quiseste"),
        ("querer", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("quis"),
        ("querer", PtPreteritoPerfeitoSimples, FirstPlural) => Some("quisemos"),
        ("querer", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("quiseram"),
        ("querer", PtImperativoAfirmativo, SecondSingular) => Some("quer"),
        ("querer", PtImperativoAfirmativo, ThirdSingular) => Some("queira"),
        ("querer", PtImperativoAfirmativo, ThirdPlural) => Some("queiram"),

        ("haver", PtPresenteIndicativo, ThirdSingular) => Some("há"),
        ("haver", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("houve"),
        ("haver", PtPreteritoImperfeito, ThirdSingular) => Some("havia"),
        ("haver", PtFuturoIndicativo, ThirdSingular) => Some("haverá"),

        ("ouvir", PtPresenteIndicativo, FirstSingular) => Some("ouço"),
        ("ouvir", PtImperativoAfirmativo, ThirdSingular) => Some("ouça"),
        ("ouvir", PtImperativoAfirmativo, ThirdPlural) => Some("ouçam"),

        ("pedir", PtPresenteIndicativo, FirstSingular) => Some("peço"),
        ("pedir", PtImperativoAfirmativo, ThirdSingular) => Some("peça"),
        ("pedir", PtImperativoAfirmativo, ThirdPlural) => Some("peçam"),

        ("despedir", PtPresenteIndicativo, FirstSingular) => Some("despeço"),
        ("despedir", PtImperativoAfirmativo, ThirdSingular) => Some("despeça"),
        ("despedir", PtImperativoAfirmativo, ThirdPlural) => Some("despeçam"),

        ("perder", PtPresenteIndicativo, FirstSingular) => Some("perco"),
        ("perder", PtImperativoAfirmativo, ThirdSingular) => Some("perca"),
        ("perder", PtImperativoAfirmativo, ThirdPlural) => Some("percam"),

        ("ler", PtPresenteIndicativo, FirstSingular) => Some("leio"),
        ("ler", PtPresenteIndicativo, SecondSingular) => Some("lês"),
        ("ler", PtPresenteIndicativo, ThirdSingular) => Some("lê"),
        ("ler", PtPresenteIndicativo, ThirdPlural) => Some("leem"),
        ("ler", PtImperativoAfirmativo, SecondSingular) => Some("lê"),
        ("ler", PtImperativoAfirmativo, ThirdSingular) => Some("leia"),
        ("ler", PtImperativoAfirmativo, ThirdPlural) => Some("leiam"),

        ("crer", PtPresenteIndicativo, FirstSingular) => Some("creio"),
        ("crer", PtPresenteIndicativo, SecondSingular) => Some("crês"),
        ("crer", PtPresenteIndicativo, ThirdSingular) => Some("crê"),
        ("crer", PtPresenteIndicativo, ThirdPlural) => Some("creem"),
        ("crer", PtImperativoAfirmativo, SecondSingular) => Some("crê"),
        ("crer", PtImperativoAfirmativo, ThirdSingular) => Some("creia"),
        ("crer", PtImperativoAfirmativo, ThirdPlural) => Some("creiam"),

        ("rir", PtPresenteIndicativo, FirstSingular) => Some("rio"),
        ("rir", PtPresenteIndicativo, SecondSingular) => Some("ris"),
        ("rir", PtPresenteIndicativo, ThirdSingular) => Some("ri"),
        ("rir", PtPresenteIndicativo, ThirdPlural) => Some("riem"),
        ("rir", PtImperativoAfirmativo, SecondSingular) => Some("ri"),
        ("rir", PtImperativoAfirmativo, ThirdSingular) => Some("ria"),
        ("rir", PtImperativoAfirmativo, ThirdPlural) => Some("riam"),

        ("sorrir", PtPresenteIndicativo, FirstSingular) => Some("sorrio"),
        ("sorrir", PtPresenteIndicativo, SecondSingular) => Some("sorris"),
        ("sorrir", PtPresenteIndicativo, ThirdSingular) => Some("sorri"),
        ("sorrir", PtPresenteIndicativo, ThirdPlural) => Some("sorriem"),
        ("sorrir", PtImperativoAfirmativo, SecondSingular) => Some("sorri"),
        ("sorrir", PtImperativoAfirmativo, ThirdSingular) => Some("sorria"),
        ("sorrir", PtImperativoAfirmativo, ThirdPlural) => Some("sorriam"),

        ("valer", PtPresenteIndicativo, FirstSingular) => Some("valho"),
        ("valer", PtImperativoAfirmativo, ThirdSingular) => Some("valha"),
        ("valer", PtImperativoAfirmativo, ThirdPlural) => Some("valham"),

        ("caber", PtPresenteIndicativo, FirstSingular) => Some("caibo"),
        ("caber", PtPreteritoPerfeitoSimples, FirstSingular) => Some("coube"),
        ("caber", PtPreteritoPerfeitoSimples, SecondSingular) => Some("coubeste"),
        ("caber", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("coube"),
        ("caber", PtPreteritoPerfeitoSimples, FirstPlural) => Some("coubemos"),
        ("caber", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("couberam"),
        ("caber", PtImperativoAfirmativo, ThirdSingular) => Some("caiba"),
        ("caber", PtImperativoAfirmativo, ThirdPlural) => Some("caibam"),

        ("manter", PtPresenteIndicativo, FirstSingular) => Some("mantenho"),
        ("manter", PtPresenteIndicativo, SecondSingular) => Some("manténs"),
        ("manter", PtPresenteIndicativo, ThirdSingular) => Some("mantém"),
        ("manter", PtPresenteIndicativo, FirstPlural) => Some("mantemos"),
        ("manter", PtPresenteIndicativo, ThirdPlural) => Some("mantêm"),
        ("manter", PtPreteritoPerfeitoSimples, FirstSingular) => Some("mantive"),
        ("manter", PtPreteritoPerfeitoSimples, SecondSingular) => Some("mantiveste"),
        ("manter", PtPreteritoPerfeitoSimples, ThirdSingular) => Some("manteve"),
        ("manter", PtPreteritoPerfeitoSimples, FirstPlural) => Some("mantivemos"),
        ("manter", PtPreteritoPerfeitoSimples, ThirdPlural) => Some("mantiveram"),
        ("manter", PtPreteritoImperfeito, FirstSingular) => Some("mantinha"),
        ("manter", PtPreteritoImperfeito, SecondSingular) => Some("mantinhas"),
        ("manter", PtPreteritoImperfeito, ThirdSingular) => Some("mantinha"),
        ("manter", PtPreteritoImperfeito, FirstPlural) => Some("mantínhamos"),
        ("manter", PtPreteritoImperfeito, ThirdPlural) => Some("mantinham"),
        ("manter", PtImperativoAfirmativo, SecondSingular) => Some("mantém"),
        ("manter", PtImperativoAfirmativo, ThirdSingular) => Some("mantenha"),
        ("manter", PtImperativoAfirmativo, ThirdPlural) => Some("mantenham"),

        _ => None,
    }
}

/// Generates all active ground-truth conjugation slots for a European Portuguese verb.
pub fn generate_verb(spec: PtVerbSpec) -> GeneratedVerb {
    let base_infinitive = if spec.is_reflexive {
        spec.infinitive
            .strip_suffix("-se")
            .expect("reflexive Portuguese verb must end with -se")
    } else {
        spec.infinitive
    };
    let stem_group = stem_group_of(base_infinitive);
    let mut conjugations = Vec::new();

    for &tense in TenseMood::PORTUGUESE_A1_A2 {
        // Mesoclisis exclusion: never generate synthetic future for reflexive Portuguese verbs.
        if spec.is_reflexive && tense == TenseMood::PtFuturoIndicativo {
            continue;
        }
        // Impersonal verbs (chover, nevar, haver) have no imperative and only 3sg.
        if spec.is_impersonal && tense.is_imperative() {
            continue;
        }
        for &person in tense.active_persons() {
            if spec.is_impersonal && person != PersonNumber::ThirdSingular {
                continue;
            }
            let base_form =
                conjugate_base(base_infinitive, stem_group, spec.pattern, tense, person);
            let category = classify_slot(base_infinitive, stem_group, tense, person, &base_form);
            let surface_form = if spec.is_reflexive {
                attach_pt_enclitic(&base_form, person)
            } else {
                base_form
            };
            conjugations.push(GeneratedConjugation {
                tense,
                person,
                category,
                form: ConjugatedForm::new(&surface_form)
                    .expect("generated Portuguese form must be valid"),
            });
        }
    }

    GeneratedVerb {
        language: Language::PortuguesePt,
        infinitive: Infinitive::new(spec.infinitive)
            .expect("curated Portuguese infinitive must be valid"),
        cefr_level: spec.cefr_level,
        stem_group,
        is_reflexive: spec.is_reflexive,
        conjugations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagar_is_classified_slot_by_slot() {
        let verb = generate_verb(PtVerbSpec {
            infinitive: "pagar",
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: false,
            pattern: PtPattern::Regular,
        });

        let find = |tense, person| {
            verb.conjugations
                .iter()
                .find(|c| c.tense == tense && c.person == person)
                .unwrap()
        };

        // Presente do indicativo: all slots regular -ar.
        for &person in TenseMood::PtPresenteIndicativo.active_persons() {
            assert_eq!(
                find(TenseMood::PtPresenteIndicativo, person).category,
                VerbCategory::RegularAr
            );
        }

        // Pretérito perfeito simples: paguei is recurring irregular; other slots are regular -ar.
        let p1 = find(
            TenseMood::PtPreteritoPerfeitoSimples,
            PersonNumber::FirstSingular,
        );
        assert_eq!(p1.form.as_str(), "paguei");
        assert_eq!(p1.category, VerbCategory::RecurringIrregular);

        let p2 = find(
            TenseMood::PtPreteritoPerfeitoSimples,
            PersonNumber::SecondSingular,
        );
        assert_eq!(p2.form.as_str(), "pagaste");
        assert_eq!(p2.category, VerbCategory::RegularAr);

        let p3 = find(
            TenseMood::PtPreteritoPerfeitoSimples,
            PersonNumber::ThirdSingular,
        );
        assert_eq!(p3.form.as_str(), "pagou");
        assert_eq!(p3.category, VerbCategory::RegularAr);

        let p4 = find(
            TenseMood::PtPreteritoPerfeitoSimples,
            PersonNumber::FirstPlural,
        );
        assert_eq!(p4.form.as_str(), "pagámos");
        assert_eq!(p4.category, VerbCategory::RegularAr);
    }

    #[test]
    fn reflexive_portuguese_verb_drops_s_before_nos_and_omits_future() {
        let verb = generate_verb(PtVerbSpec {
            infinitive: "levantar-se",
            cefr_level: CefrLevel::A1,
            is_reflexive: true,
            is_impersonal: false,
            pattern: PtPattern::Regular,
        });

        assert!(
            !verb
                .conjugations
                .iter()
                .any(|c| c.tense == TenseMood::PtFuturoIndicativo),
            "reflexive Portuguese verb must omit synthetic future to prevent mesoclisis"
        );

        let find = |tense, person| {
            verb.conjugations
                .iter()
                .find(|c| c.tense == tense && c.person == person)
                .unwrap()
        };

        assert_eq!(
            find(TenseMood::PtPresenteIndicativo, PersonNumber::FirstSingular)
                .form
                .as_str(),
            "levanto-me"
        );
        assert_eq!(
            find(TenseMood::PtPresenteIndicativo, PersonNumber::FirstPlural)
                .form
                .as_str(),
            "levantamo-nos"
        );
        assert_eq!(
            find(
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::FirstPlural
            )
            .form
            .as_str(),
            "levantámo-nos"
        );
        assert_eq!(
            find(
                TenseMood::PtImperativoAfirmativo,
                PersonNumber::SecondSingular
            )
            .form
            .as_str(),
            "levanta-te"
        );
    }

    #[test]
    fn impersonal_verb_generates_only_third_person_singular() {
        let verb = generate_verb(PtVerbSpec {
            infinitive: "chover",
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: true,
            pattern: PtPattern::Regular,
        });

        assert_eq!(verb.conjugations.len(), 4);
        assert!(
            verb.conjugations
                .iter()
                .all(|c| c.person == PersonNumber::ThirdSingular && !c.tense.is_imperative())
        );
    }
}
