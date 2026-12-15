use crate::domain::{
    CefrLevel, ConjugatedForm, Infinitive, Language, PersonNumber, StemGroup, TenseMood,
    VerbCategory,
};
use crate::morphology::{GeneratedConjugation, GeneratedVerb, replace_last};

/// Irregular paradigm patterns for European Spanish (`es-ES`, post-2010 RAE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EsPattern {
    /// Strictly regular `-ar`, `-er`, or `-ir` (including automatic orthographic
    /// adjustments `-gar`, `-car`, `-zar`, `-ger`, `-gir`, `-guir`).
    Regular,
    /// Boot stem change `e -> ie` in `-ar` or `-er` (`pensar`, `empezar`, `entender`).
    BootEtoIe,
    /// Boot stem change `o -> ue` in `-ar` or `-er` (`encontrar`, `volver`, `almorzar`).
    BootOtoUe,
    /// `-ir` verb with `e -> ie` in present/imperative and `e -> i` in 3rd-person preterite
    /// and gerund (`preferir`, `sentir`, `mentir`, `divertir`).
    IrEtoIeI,
    /// `-ir` verb with `e -> i` in present/imperative, 3rd-person preterite, and gerund
    /// (`pedir`, `servir`, `repetir`, `seguir`, `conseguir`, `vestir`, `elegir`, `despedir`).
    IrEtoI,
    /// `-ir` verb with `o -> ue` in present/imperative and `o -> u` in 3rd-person preterite
    /// and gerund (`dormir`, `morir`).
    IrOtoUeU,
    /// `-cer` / `-cir` preceded by vowel (`conocer -> conozco`, `parecer`, `ofrecer`).
    CerCirZco,
    /// `-ducir` (`conducir`, `traducir`, `producir`): `-zco` in present/imperative and `-duj-` in preterite.
    Ducir,
    /// `-uir` (not `-guir`): `-uy-` in present/imperative, `i -> y` in 3rd-person preterite and gerund (`construir`, `incluir`, `huir`).
    Uir,
    /// `-eer` / `-aer` vowel-stem hiatus verbs (`leer`, `creer`).
    Eer,
    /// `-iar` with acute `í` in rhizotonic forms (`enviar`, `confiar`).
    IarAccented,
    /// `-uar` with acute `ú` in rhizotonic forms (`continuar`, `actuar`).
    UarAccented,
    /// Regular except for an irregular past participle (`abrir -> abierto`, `escribir -> escrito`, `romper -> roto`, `cubrir -> cubierto`, `descubrir -> descubierto`).
    IrregularParticiple(&'static str),
    /// Boot `o -> ue` with an irregular past participle (`volver -> vuelto`, `devolver -> devuelto`, `resolver -> resuelto`).
    BootOtoUeParticiple(&'static str),
    /// Verb with bespoke irregular forms (`ser`, `estar`, `tener`, etc.).
    Irregular(&'static str),
}

/// Specification for generating one European Spanish verb.
#[derive(Debug, Clone, Copy)]
pub struct EsVerbSpec {
    pub infinitive: &'static str,
    pub cefr_level: CefrLevel,
    pub is_reflexive: bool,
    pub is_impersonal: bool,
    pub pattern: EsPattern,
}

fn estar_present(person: PersonNumber) -> &'static str {
    match person {
        PersonNumber::FirstSingular => "estoy",
        PersonNumber::SecondSingular => "estás",
        PersonNumber::ThirdSingular => "está",
        PersonNumber::FirstPlural => "estamos",
        PersonNumber::ThirdPlural => "están",
    }
}

fn haber_present(person: PersonNumber) -> &'static str {
    match person {
        PersonNumber::FirstSingular => "he",
        PersonNumber::SecondSingular => "has",
        PersonNumber::ThirdSingular => "ha",
        PersonNumber::FirstPlural => "hemos",
        PersonNumber::ThirdPlural => "han",
    }
}

fn strip_es_suffix(base_infinitive: &str, stem_group: StemGroup) -> Option<&str> {
    match stem_group {
        StemGroup::Ar => base_infinitive.strip_suffix("ar"),
        StemGroup::Er => base_infinitive.strip_suffix("er"),
        StemGroup::Ir => base_infinitive
            .strip_suffix("ir")
            .or_else(|| base_infinitive.strip_suffix("ír")),
    }
}

/// Computes the strictly regular post-2010 RAE European Spanish simple form
/// (without orthographic or stem-change adjustments) for a base infinitive.
pub fn regular_simple_form(
    base_infinitive: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
) -> Option<String> {
    let stem = strip_es_suffix(base_infinitive, stem_group)?;
    let ending = match (stem_group, tense, person) {
        (StemGroup::Ar, TenseMood::EsPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Ar, TenseMood::EsPresenteIndicativo, PersonNumber::SecondSingular) => "as",
        (StemGroup::Ar, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Ar, TenseMood::EsPresenteIndicativo, PersonNumber::FirstPlural) => "amos",
        (StemGroup::Ar, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdPlural) => "an",
        (StemGroup::Ar, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstSingular) => "é",
        (StemGroup::Ar, TenseMood::EsPreteritoIndefinido, PersonNumber::SecondSingular) => "aste",
        (StemGroup::Ar, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdSingular) => "ó",
        (StemGroup::Ar, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstPlural) => "amos",
        (StemGroup::Ar, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdPlural) => "aron",
        (StemGroup::Ar, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstSingular) => "aba",
        (StemGroup::Ar, TenseMood::EsPreteritoImperfecto, PersonNumber::SecondSingular) => "abas",
        (StemGroup::Ar, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdSingular) => "aba",
        (StemGroup::Ar, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstPlural) => "ábamos",
        (StemGroup::Ar, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdPlural) => "aban",
        (StemGroup::Ar, TenseMood::EsFuturoSimple, PersonNumber::FirstSingular) => "aré",
        (StemGroup::Ar, TenseMood::EsFuturoSimple, PersonNumber::SecondSingular) => "arás",
        (StemGroup::Ar, TenseMood::EsFuturoSimple, PersonNumber::ThirdSingular) => "ará",
        (StemGroup::Ar, TenseMood::EsFuturoSimple, PersonNumber::FirstPlural) => "aremos",
        (StemGroup::Ar, TenseMood::EsFuturoSimple, PersonNumber::ThirdPlural) => "arán",
        (StemGroup::Ar, TenseMood::EsImperativoAfirmativo, PersonNumber::SecondSingular) => "a",
        (StemGroup::Ar, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Ar, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdPlural) => "en",

        (StemGroup::Er, TenseMood::EsPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Er, TenseMood::EsPresenteIndicativo, PersonNumber::SecondSingular) => "es",
        (StemGroup::Er, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Er, TenseMood::EsPresenteIndicativo, PersonNumber::FirstPlural) => "emos",
        (StemGroup::Er, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdPlural) => "en",
        (StemGroup::Er, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstSingular) => "í",
        (StemGroup::Er, TenseMood::EsPreteritoIndefinido, PersonNumber::SecondSingular) => "iste",
        (StemGroup::Er, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdSingular) => "ió",
        (StemGroup::Er, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstPlural) => "imos",
        (StemGroup::Er, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdPlural) => "ieron",
        (StemGroup::Er, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstSingular) => "ía",
        (StemGroup::Er, TenseMood::EsPreteritoImperfecto, PersonNumber::SecondSingular) => "ías",
        (StemGroup::Er, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdSingular) => "ía",
        (StemGroup::Er, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstPlural) => "íamos",
        (StemGroup::Er, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdPlural) => "ían",
        (StemGroup::Er, TenseMood::EsFuturoSimple, PersonNumber::FirstSingular) => "eré",
        (StemGroup::Er, TenseMood::EsFuturoSimple, PersonNumber::SecondSingular) => "erás",
        (StemGroup::Er, TenseMood::EsFuturoSimple, PersonNumber::ThirdSingular) => "erá",
        (StemGroup::Er, TenseMood::EsFuturoSimple, PersonNumber::FirstPlural) => "eremos",
        (StemGroup::Er, TenseMood::EsFuturoSimple, PersonNumber::ThirdPlural) => "erán",
        (StemGroup::Er, TenseMood::EsImperativoAfirmativo, PersonNumber::SecondSingular) => "e",
        (StemGroup::Er, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Er, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdPlural) => "an",

        (StemGroup::Ir, TenseMood::EsPresenteIndicativo, PersonNumber::FirstSingular) => "o",
        (StemGroup::Ir, TenseMood::EsPresenteIndicativo, PersonNumber::SecondSingular) => "es",
        (StemGroup::Ir, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdSingular) => "e",
        (StemGroup::Ir, TenseMood::EsPresenteIndicativo, PersonNumber::FirstPlural) => "imos",
        (StemGroup::Ir, TenseMood::EsPresenteIndicativo, PersonNumber::ThirdPlural) => "en",
        (StemGroup::Ir, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstSingular) => "í",
        (StemGroup::Ir, TenseMood::EsPreteritoIndefinido, PersonNumber::SecondSingular) => "iste",
        (StemGroup::Ir, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdSingular) => "ió",
        (StemGroup::Ir, TenseMood::EsPreteritoIndefinido, PersonNumber::FirstPlural) => "imos",
        (StemGroup::Ir, TenseMood::EsPreteritoIndefinido, PersonNumber::ThirdPlural) => "ieron",
        (StemGroup::Ir, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstSingular) => "ía",
        (StemGroup::Ir, TenseMood::EsPreteritoImperfecto, PersonNumber::SecondSingular) => "ías",
        (StemGroup::Ir, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdSingular) => "ía",
        (StemGroup::Ir, TenseMood::EsPreteritoImperfecto, PersonNumber::FirstPlural) => "íamos",
        (StemGroup::Ir, TenseMood::EsPreteritoImperfecto, PersonNumber::ThirdPlural) => "ían",
        (StemGroup::Ir, TenseMood::EsFuturoSimple, PersonNumber::FirstSingular) => "iré",
        (StemGroup::Ir, TenseMood::EsFuturoSimple, PersonNumber::SecondSingular) => "irás",
        (StemGroup::Ir, TenseMood::EsFuturoSimple, PersonNumber::ThirdSingular) => "irá",
        (StemGroup::Ir, TenseMood::EsFuturoSimple, PersonNumber::FirstPlural) => "iremos",
        (StemGroup::Ir, TenseMood::EsFuturoSimple, PersonNumber::ThirdPlural) => "irán",
        (StemGroup::Ir, TenseMood::EsImperativoAfirmativo, PersonNumber::SecondSingular) => "e",
        (StemGroup::Ir, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdSingular) => "a",
        (StemGroup::Ir, TenseMood::EsImperativoAfirmativo, PersonNumber::ThirdPlural) => "an",

        _ => return None,
    };
    Some(format!("{stem}{ending}"))
}

fn apply_es_orthography(stem: &str, stem_group: StemGroup, ending: &str) -> String {
    let starts_e = ending.starts_with('e') || ending.starts_with('é');
    let starts_ao = ending.starts_with('a') || ending.starts_with('o');
    let adjusted_stem = match stem_group {
        StemGroup::Ar if starts_e => {
            if let Some(prefix) = stem.strip_suffix('g') {
                format!("{prefix}gu")
            } else if let Some(prefix) = stem.strip_suffix('c') {
                format!("{prefix}qu")
            } else if let Some(prefix) = stem.strip_suffix('z') {
                format!("{prefix}c")
            } else {
                stem.to_owned()
            }
        },
        StemGroup::Er if starts_ao => {
            if let Some(prefix) = stem.strip_suffix('g') {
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

fn stem_ends_in_vowel(stem: &str) -> bool {
    matches!(stem.chars().last(), Some('a' | 'e' | 'i' | 'o' | 'u'))
}

/// Deterministic slot-level regularity classifier for European Spanish.
///
/// For `EsEstarGerundio` and `EsPreteritoPerfectoCompuesto`, classification is
/// strictly based on the target verb's gerund or past participle, never on the
/// auxiliary verb (`estar` or `haber`).
pub fn classify_slot(
    base_infinitive: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
    base_form: &str,
) -> VerbCategory {
    let Some(stem) = strip_es_suffix(base_infinitive, stem_group) else {
        return VerbCategory::NonRecurringIrregular;
    };

    match tense {
        TenseMood::EsEstarGerundio => {
            let gerund = base_form.split_whitespace().last().unwrap_or(base_form);
            return classify_gerund(base_infinitive, stem, stem_group, gerund);
        },
        TenseMood::EsPreteritoPerfectoCompuesto => {
            let participle = base_form.split_whitespace().last().unwrap_or(base_form);
            return classify_participle(stem, stem_group, participle);
        },
        _ => {},
    }

    let Some(regular) = regular_simple_form(base_infinitive, stem_group, tense, person) else {
        return VerbCategory::NonRecurringIrregular;
    };
    if base_form == regular {
        return stem_group.regular_category();
    }
    if is_recurring_irregular_simple(base_infinitive, stem, stem_group, tense, person, base_form) {
        VerbCategory::RecurringIrregular
    } else {
        VerbCategory::NonRecurringIrregular
    }
}

fn classify_gerund(
    base_infinitive: &str,
    stem: &str,
    stem_group: StemGroup,
    gerund: &str,
) -> VerbCategory {
    let regular = match stem_group {
        StemGroup::Ar => format!("{stem}ando"),
        StemGroup::Er | StemGroup::Ir => format!("{stem}iendo"),
    };
    if gerund == regular {
        return stem_group.regular_category();
    }
    // Unstressed i -> y after vowel or -uir (leyendo, creyendo, oyendo, cayendo, construyendo, trayendo).
    if matches!(stem_group, StemGroup::Er | StemGroup::Ir)
        && (stem_ends_in_vowel(stem) || base_infinitive == "oír")
    {
        let y_stem = if base_infinitive == "oír" {
            "o"
        } else {
            stem
        };
        if gerund == format!("{y_stem}yendo") {
            return VerbCategory::RecurringIrregular;
        }
    }
    // -ir stem vowel raising e->i (pidiendo, sirviendo, sintiendo, viniendo, diciendo, riendo) and o->u (durmiendo, muriendo).
    if stem_group == StemGroup::Ir {
        if let Some(raised) = replace_last(stem, "e", "i") {
            if gerund == format!("{raised}iendo") {
                return VerbCategory::RecurringIrregular;
            }
            // reír -> riendo, sonreír -> sonriendo (double i collapses).
            if let Some(stripped) = raised.strip_suffix('i')
                && gerund == format!("{stripped}iendo")
            {
                return VerbCategory::RecurringIrregular;
            }
        }
        if let Some(raised) = replace_last(stem, "o", "u")
            && gerund == format!("{raised}iendo")
        {
            return VerbCategory::RecurringIrregular;
        }
    }
    VerbCategory::NonRecurringIrregular
}

fn classify_participle(stem: &str, stem_group: StemGroup, participle: &str) -> VerbCategory {
    let regular = match stem_group {
        StemGroup::Ar => format!("{stem}ado"),
        StemGroup::Er | StemGroup::Ir => format!("{stem}ido"),
    };
    if participle == regular {
        return stem_group.regular_category();
    }
    // Hiatus -ído after stem vowel a/e/o (leído, creído, oído, caído, traído, reído, sonreído).
    if matches!(stem_group, StemGroup::Er | StemGroup::Ir)
        && matches!(stem.chars().last(), Some('a' | 'e' | 'o'))
        && participle == format!("{stem}ído")
    {
        return VerbCategory::RecurringIrregular;
    }
    VerbCategory::NonRecurringIrregular
}

fn is_recurring_irregular_simple(
    base_infinitive: &str,
    stem: &str,
    stem_group: StemGroup,
    tense: TenseMood,
    person: PersonNumber,
    base_form: &str,
) -> bool {
    let Some(regular) = regular_simple_form(base_infinitive, stem_group, tense, person) else {
        return false;
    };
    let ending = &regular[stem.len()..];

    // Rule ES-1: Pure orthographic consonant adjustment (-gar, -car, -zar, -ger, -gir, -guir).
    if apply_es_orthography(stem, stem_group, ending) == base_form {
        return true;
    }

    // Rule ES-2: -cer/-cir after vowel -> -zc- before a/o.
    if (base_infinitive.ends_with("cer") || base_infinitive.ends_with("cir"))
        && let Some(prefix) = stem.strip_suffix('c')
        && stem_ends_in_vowel(prefix)
        && (ending.starts_with('a') || ending.starts_with('o'))
        && format!("{prefix}zc{ending}") == base_form
    {
        return true;
    }

    // Rule ES-3: -ducir preterite -> -duj-.
    if base_infinitive.ends_with("ducir") && tense == TenseMood::EsPreteritoIndefinido {
        let prefix = &base_infinitive[..base_infinitive.len() - "ducir".len()];
        let duj = match person {
            PersonNumber::FirstSingular => format!("{prefix}duje"),
            PersonNumber::SecondSingular => format!("{prefix}dujiste"),
            PersonNumber::ThirdSingular => format!("{prefix}dujo"),
            PersonNumber::FirstPlural => format!("{prefix}dujimos"),
            PersonNumber::ThirdPlural => format!("{prefix}dujeron"),
        };
        if base_form == duj {
            return true;
        }
    }

    // Rule ES-4: -uir (not -guir) -> -uy- before a/e/o and i->y in 3sg/3pl preterite.
    if base_infinitive.ends_with("uir") && !base_infinitive.ends_with("guir") {
        if matches!(
            (tense, person),
            (
                TenseMood::EsPresenteIndicativo,
                PersonNumber::FirstSingular
                    | PersonNumber::SecondSingular
                    | PersonNumber::ThirdSingular
                    | PersonNumber::ThirdPlural
            ) | (TenseMood::EsImperativoAfirmativo, _)
        ) && format!("{stem}y{ending}") == base_form
        {
            return true;
        }
        if tense == TenseMood::EsPreteritoIndefinido {
            if base_infinitive == "huir"
                && person == PersonNumber::FirstSingular
                && base_form == "hui"
            {
                return true;
            }
            if matches!(
                person,
                PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
            ) {
                let expected = match person {
                    PersonNumber::ThirdSingular => format!("{stem}yó"),
                    PersonNumber::ThirdPlural => format!("{stem}yeron"),
                    _ => unreachable!(),
                };
                if base_form == expected {
                    return true;
                }
            }
        }
    }

    // Rule ES-5: Vowel-stem -er/-ir hiatus í and i->y in preterite (leer, creer, caer, oír).
    if matches!(stem_group, StemGroup::Er | StemGroup::Ir)
        && tense == TenseMood::EsPreteritoIndefinido
        && (stem_ends_in_vowel(stem) || base_infinitive == "oír")
    {
        let vstem = if base_infinitive == "oír" {
            "o"
        } else {
            stem
        };
        let expected = match person {
            PersonNumber::SecondSingular => format!("{vstem}íste"),
            PersonNumber::ThirdSingular => format!("{vstem}yó"),
            PersonNumber::FirstPlural => format!("{vstem}ímos"),
            PersonNumber::ThirdPlural => format!("{vstem}yeron"),
            PersonNumber::FirstSingular => format!("{vstem}í"),
        };
        if base_form == expected {
            return true;
        }
    }

    // Rule ES-6: Boot vowel alternations (e->ie, o->ue, -ir e->i) and -ir preterite 3sg/3pl raising (e->i, o->u).
    let is_boot_slot = matches!(
        (tense, person),
        (
            TenseMood::EsPresenteIndicativo,
            PersonNumber::FirstSingular
                | PersonNumber::SecondSingular
                | PersonNumber::ThirdSingular
                | PersonNumber::ThirdPlural
        ) | (TenseMood::EsImperativoAfirmativo, _)
    );
    if is_boot_slot {
        if let Some(changed) = replace_last(stem, "e", "ie")
            && apply_es_orthography(&changed, stem_group, ending) == base_form
        {
            return true;
        }
        if let Some(changed) = replace_last(stem, "o", "ue")
            && apply_es_orthography(&changed, stem_group, ending) == base_form
        {
            return true;
        }
        if stem_group == StemGroup::Ir
            && let Some(changed) = replace_last(stem, "e", "i")
            && apply_es_orthography(&changed, stem_group, ending) == base_form
        {
            return true;
        }
    }

    if stem_group == StemGroup::Ir
        && tense == TenseMood::EsPreteritoIndefinido
        && matches!(
            person,
            PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
        )
    {
        if let Some(raised) = replace_last(stem, "e", "i")
            && format!("{raised}{ending}") == base_form
        {
            return true;
        }
        if let Some(raised) = replace_last(stem, "o", "u")
            && format!("{raised}{ending}") == base_form
        {
            return true;
        }
    }

    // Rule ES-7: -iar / -uar accented rhizotonic forms (enviar -> envío, continuar -> continúo).
    if stem_group == StemGroup::Ar && is_boot_slot {
        if let Some(prefix) = stem.strip_suffix('i')
            && format!("{prefix}í{ending}") == base_form
        {
            return true;
        }
        if let Some(prefix) = stem.strip_suffix('u')
            && format!("{prefix}ú{ending}") == base_form
        {
            return true;
        }
    }

    // Rule ES-8: Syncopated future stems (-dr- and dropped -e-: tendré, vendré, pondré, saldré, valdré, podré, sabré, querré, habré).
    if tense == TenseMood::EsFuturoSimple {
        let fut_ending = match person {
            PersonNumber::FirstSingular => "é",
            PersonNumber::SecondSingular => "ás",
            PersonNumber::ThirdSingular => "á",
            PersonNumber::FirstPlural => "emos",
            PersonNumber::ThirdPlural => "án",
        };
        if matches!(
            base_infinitive,
            "tener" | "venir" | "poner" | "salir" | "valer"
        ) && format!("{stem}dr{fut_ending}") == base_form
        {
            return true;
        }
        if matches!(base_infinitive, "poder" | "saber" | "querer" | "haber")
            && format!("{stem}r{fut_ending}") == base_form
        {
            return true;
        }
    }

    false
}

/// Attaches Spanish affirmative imperative enclitic pronoun (`te` / `se`) with
/// RAE accent placement for esdrújula (antepenultimate-stressed) forms.
fn attach_es_imperative_enclitic(base_imperative: &str, person: PersonNumber) -> String {
    let clitic = match person {
        PersonNumber::SecondSingular => "te",
        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural => "se",
        PersonNumber::FirstSingular | PersonNumber::FirstPlural => {
            unreachable!("imperative omits 1st person")
        },
    };
    let accented_base = add_accent_for_enclitic(base_imperative);
    format!("{accented_base}{clitic}")
}

fn has_written_accent(word: &str) -> bool {
    word.chars()
        .any(|c| matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú'))
}

fn is_vowel(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü'
    )
}

fn is_strong_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'o' | 'á' | 'é' | 'ó')
}

/// Splits a Spanish word into rough syllable vowel-nucleus index ranges (char indices)
/// sufficient to locate the stressed vowel of an affirmative imperative form.
fn vowel_clusters(chars: &[char]) -> Vec<(usize, usize)> {
    let mut clusters = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Ignore silent 'u' in 'qu' / 'gu' before 'e'/'i'.
        if chars[i] == 'u'
            && i > 0
            && matches!(chars[i - 1], 'q' | 'g')
            && i + 1 < chars.len()
            && matches!(chars[i + 1], 'e' | 'i' | 'é' | 'í')
        {
            i += 1;
            continue;
        }
        if is_vowel(chars[i]) {
            let start = i;
            let mut end = i + 1;
            // Diphthong: weak + strong, strong + weak, or weak + weak (not two strongs).
            while end < chars.len() && is_vowel(chars[end]) {
                let prev = chars[end - 1];
                let next = chars[end];
                if is_strong_vowel(prev) && is_strong_vowel(next) {
                    break;
                }
                end += 1;
            }
            clusters.push((start, end));
            i = end;
        } else {
            i += 1;
        }
    }
    clusters
}

fn accent_vowel(c: char) -> char {
    match c {
        'a' => 'á',
        'e' => 'é',
        'i' => 'í',
        'o' => 'ó',
        'u' => 'ú',
        other => other,
    }
}

/// Adds an acute accent to the stressed vowel of a 2+-syllable Spanish imperative
/// ending in a vowel or `n` when an enclitic syllable (`te` / `se`) makes it esdrújula.
fn add_accent_for_enclitic(word: &str) -> String {
    if has_written_accent(word) {
        return word.to_owned();
    }
    let mut chars: Vec<char> = word.chars().collect();
    let clusters = vowel_clusters(&chars);
    // Monosyllabic imperatives (ve -> vete, pon -> ponte, ten -> tente, ven -> vente, sal -> salte)
    // become llana ending in a vowel after adding `te`, so they take NO accent.
    if clusters.len() < 2 {
        return word.to_owned();
    }
    // Spanish imperatives ending in a vowel or 'n' are stressed on the penultimate syllable.
    let (start, end) = clusters[clusters.len() - 2];
    // In a diphthong, accent falls on the strong vowel (or the second weak vowel in iu/ui).
    let target = (start..end)
        .find(|&idx| is_strong_vowel(chars[idx]))
        .unwrap_or(end - 1);
    chars[target] = accent_vowel(chars[target]);
    chars.into_iter().collect()
}

fn attach_es_proclitic(base_form: &str, person: PersonNumber) -> String {
    let clitic = match person {
        PersonNumber::FirstSingular => "me",
        PersonNumber::SecondSingular => "te",
        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural => "se",
        PersonNumber::FirstPlural => "nos",
    };
    format!("{clitic} {base_form}")
}

fn stem_group_of(base_infinitive: &str) -> StemGroup {
    if base_infinitive.ends_with("ar") {
        StemGroup::Ar
    } else if base_infinitive.ends_with("er") {
        StemGroup::Er
    } else {
        StemGroup::Ir
    }
}

fn conjugate_gerund(base_infinitive: &str, stem_group: StemGroup, pattern: EsPattern) -> String {
    if let EsPattern::Irregular(key) = pattern
        && let Some(g) = irregular_gerund(key)
    {
        return g.to_owned();
    }
    let stem =
        strip_es_suffix(base_infinitive, stem_group).expect("Spanish verb ends in ar/er/ir/ír");
    match pattern {
        EsPattern::IrEtoIeI | EsPattern::IrEtoI => {
            let raised = replace_last(stem, "e", "i").expect("stem contains e");
            format!("{raised}iendo")
        },
        EsPattern::IrOtoUeU => {
            let raised = replace_last(stem, "o", "u").expect("stem contains o");
            format!("{raised}iendo")
        },
        EsPattern::Uir | EsPattern::Eer => format!("{stem}yendo"),
        _ => match stem_group {
            StemGroup::Ar => format!("{stem}ando"),
            StemGroup::Er | StemGroup::Ir => format!("{stem}iendo"),
        },
    }
}

fn conjugate_participle(
    base_infinitive: &str,
    stem_group: StemGroup,
    pattern: EsPattern,
) -> String {
    match pattern {
        EsPattern::IrregularParticiple(p) | EsPattern::BootOtoUeParticiple(p) => {
            return (*p).to_owned();
        },
        EsPattern::Irregular(key) => {
            if let Some(p) = irregular_participle(key) {
                return p.to_owned();
            }
        },
        _ => {},
    }
    let stem =
        strip_es_suffix(base_infinitive, stem_group).expect("Spanish verb ends in ar/er/ir/ír");
    match pattern {
        EsPattern::Eer => format!("{stem}ído"),
        _ => match stem_group {
            StemGroup::Ar => format!("{stem}ado"),
            StemGroup::Er | StemGroup::Ir => format!("{stem}ido"),
        },
    }
}

fn conjugate_base(
    base_infinitive: &str,
    stem_group: StemGroup,
    pattern: EsPattern,
    tense: TenseMood,
    person: PersonNumber,
) -> String {
    match tense {
        TenseMood::EsEstarGerundio => {
            let gerund = conjugate_gerund(base_infinitive, stem_group, pattern);
            return format!("{} {gerund}", estar_present(person));
        },
        TenseMood::EsPreteritoPerfectoCompuesto => {
            let participle = conjugate_participle(base_infinitive, stem_group, pattern);
            return format!("{} {participle}", haber_present(person));
        },
        _ => {},
    }

    if let EsPattern::Irregular(key) = pattern
        && let Some(form) = irregular_override(key, tense, person)
    {
        return form.to_owned();
    }

    let stem =
        strip_es_suffix(base_infinitive, stem_group).expect("Spanish verb ends in ar/er/ir/ír");
    let regular = regular_simple_form(base_infinitive, stem_group, tense, person)
        .expect("valid Spanish slot");
    let ending = &regular[stem.len()..];

    let is_boot = matches!(
        (tense, person),
        (
            TenseMood::EsPresenteIndicativo,
            PersonNumber::FirstSingular
                | PersonNumber::SecondSingular
                | PersonNumber::ThirdSingular
                | PersonNumber::ThirdPlural
        ) | (TenseMood::EsImperativoAfirmativo, _)
    );
    let is_pret_3 = tense == TenseMood::EsPreteritoIndefinido
        && matches!(
            person,
            PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
        );

    match pattern {
        EsPattern::Regular | EsPattern::IrregularParticiple(_) | EsPattern::Irregular(_) => {
            apply_es_orthography(stem, stem_group, ending)
        },
        EsPattern::BootEtoIe => {
            let s = if is_boot {
                replace_last(stem, "e", "ie").expect("BootEtoIe stem contains e")
            } else {
                stem.to_owned()
            };
            apply_es_orthography(&s, stem_group, ending)
        },
        EsPattern::BootOtoUe | EsPattern::BootOtoUeParticiple(_) => {
            let s = if is_boot {
                replace_last(stem, "o", "ue").expect("BootOtoUe stem contains o")
            } else {
                stem.to_owned()
            };
            apply_es_orthography(&s, stem_group, ending)
        },
        EsPattern::IrEtoIeI => {
            let s = if is_boot {
                replace_last(stem, "e", "ie").expect("IrEtoIeI stem contains e")
            } else if is_pret_3 {
                replace_last(stem, "e", "i").expect("IrEtoIeI stem contains e")
            } else {
                stem.to_owned()
            };
            apply_es_orthography(&s, stem_group, ending)
        },
        EsPattern::IrEtoI => {
            let s = if is_boot || is_pret_3 {
                replace_last(stem, "e", "i").expect("IrEtoI stem contains e")
            } else {
                stem.to_owned()
            };
            apply_es_orthography(&s, stem_group, ending)
        },
        EsPattern::IrOtoUeU => {
            let s = if is_boot {
                replace_last(stem, "o", "ue").expect("IrOtoUeU stem contains o")
            } else if is_pret_3 {
                replace_last(stem, "o", "u").expect("IrOtoUeU stem contains o")
            } else {
                stem.to_owned()
            };
            apply_es_orthography(&s, stem_group, ending)
        },
        EsPattern::CerCirZco => {
            if matches!(
                (tense, person),
                (TenseMood::EsPresenteIndicativo, PersonNumber::FirstSingular)
                    | (
                        TenseMood::EsImperativoAfirmativo,
                        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
                    )
            ) {
                let prefix = stem.strip_suffix('c').expect("CerCirZco stem ends in c");
                format!("{prefix}zc{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
        EsPattern::Ducir => {
            if tense == TenseMood::EsPreteritoIndefinido {
                let prefix = &base_infinitive[..base_infinitive.len() - "ducir".len()];
                match person {
                    PersonNumber::FirstSingular => format!("{prefix}duje"),
                    PersonNumber::SecondSingular => format!("{prefix}dujiste"),
                    PersonNumber::ThirdSingular => format!("{prefix}dujo"),
                    PersonNumber::FirstPlural => format!("{prefix}dujimos"),
                    PersonNumber::ThirdPlural => format!("{prefix}dujeron"),
                }
            } else if matches!(
                (tense, person),
                (TenseMood::EsPresenteIndicativo, PersonNumber::FirstSingular)
                    | (
                        TenseMood::EsImperativoAfirmativo,
                        PersonNumber::ThirdSingular | PersonNumber::ThirdPlural
                    )
            ) {
                let prefix = stem.strip_suffix('c').expect("Ducir stem ends in c");
                format!("{prefix}zc{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
        EsPattern::Uir => {
            if is_boot {
                format!("{stem}y{ending}")
            } else if base_infinitive == "huir"
                && tense == TenseMood::EsPreteritoIndefinido
                && person == PersonNumber::FirstSingular
            {
                // Post-2010 RAE: monosyllabic diphthong `hui` takes no accent.
                "hui".to_owned()
            } else if is_pret_3 {
                match person {
                    PersonNumber::ThirdSingular => format!("{stem}yó"),
                    PersonNumber::ThirdPlural => format!("{stem}yeron"),
                    _ => unreachable!(),
                }
            } else {
                format!("{stem}{ending}")
            }
        },
        EsPattern::Eer => {
            if tense == TenseMood::EsPreteritoIndefinido {
                match person {
                    PersonNumber::FirstSingular => format!("{stem}í"),
                    PersonNumber::SecondSingular => format!("{stem}íste"),
                    PersonNumber::ThirdSingular => format!("{stem}yó"),
                    PersonNumber::FirstPlural => format!("{stem}ímos"),
                    PersonNumber::ThirdPlural => format!("{stem}yeron"),
                }
            } else {
                format!("{stem}{ending}")
            }
        },
        EsPattern::IarAccented => {
            if is_boot {
                let prefix = stem.strip_suffix('i').expect("IarAccented stem ends in i");
                format!("{prefix}í{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
        EsPattern::UarAccented => {
            if is_boot {
                let prefix = stem.strip_suffix('u').expect("UarAccented stem ends in u");
                format!("{prefix}ú{ending}")
            } else {
                format!("{stem}{ending}")
            }
        },
    }
}

fn irregular_gerund(key: &str) -> Option<&'static str> {
    match key {
        "ir" => Some("yendo"),
        "poder" => Some("pudiendo"),
        "venir" => Some("viniendo"),
        "decir" => Some("diciendo"),
        "oír" => Some("oyendo"),
        "caer" => Some("cayendo"),
        "traer" => Some("trayendo"),
        "reír" => Some("riendo"),
        "sonreír" => Some("sonriendo"),
        "morir" => Some("muriendo"),
        _ => None,
    }
}

fn irregular_participle(key: &str) -> Option<&'static str> {
    match key {
        "hacer" => Some("hecho"),
        "decir" => Some("dicho"),
        "ver" => Some("visto"),
        "poner" => Some("puesto"),
        "morir" => Some("muerto"),
        "oír" => Some("oído"),
        "caer" => Some("caído"),
        "traer" => Some("traído"),
        "reír" => Some("reído"),
        "sonreír" => Some("sonreído"),
        _ => None,
    }
}

fn irregular_override(key: &str, tense: TenseMood, person: PersonNumber) -> Option<&'static str> {
    use PersonNumber::*;
    use TenseMood::*;
    match (key, tense, person) {
        ("ser", EsPresenteIndicativo, FirstSingular) => Some("soy"),
        ("ser", EsPresenteIndicativo, SecondSingular) => Some("eres"),
        ("ser", EsPresenteIndicativo, ThirdSingular) => Some("es"),
        ("ser", EsPresenteIndicativo, FirstPlural) => Some("somos"),
        ("ser", EsPresenteIndicativo, ThirdPlural) => Some("son"),
        ("ser", EsPreteritoIndefinido, FirstSingular) => Some("fui"),
        ("ser", EsPreteritoIndefinido, SecondSingular) => Some("fuiste"),
        ("ser", EsPreteritoIndefinido, ThirdSingular) => Some("fue"),
        ("ser", EsPreteritoIndefinido, FirstPlural) => Some("fuimos"),
        ("ser", EsPreteritoIndefinido, ThirdPlural) => Some("fueron"),
        ("ser", EsPreteritoImperfecto, FirstSingular) => Some("era"),
        ("ser", EsPreteritoImperfecto, SecondSingular) => Some("eras"),
        ("ser", EsPreteritoImperfecto, ThirdSingular) => Some("era"),
        ("ser", EsPreteritoImperfecto, FirstPlural) => Some("éramos"),
        ("ser", EsPreteritoImperfecto, ThirdPlural) => Some("eran"),
        ("ser", EsImperativoAfirmativo, SecondSingular) => Some("sé"),
        ("ser", EsImperativoAfirmativo, ThirdSingular) => Some("sea"),
        ("ser", EsImperativoAfirmativo, ThirdPlural) => Some("sean"),

        ("estar", EsPresenteIndicativo, FirstSingular) => Some("estoy"),
        ("estar", EsPresenteIndicativo, SecondSingular) => Some("estás"),
        ("estar", EsPresenteIndicativo, ThirdSingular) => Some("está"),
        ("estar", EsPresenteIndicativo, ThirdPlural) => Some("están"),
        ("estar", EsPreteritoIndefinido, FirstSingular) => Some("estuve"),
        ("estar", EsPreteritoIndefinido, SecondSingular) => Some("estuviste"),
        ("estar", EsPreteritoIndefinido, ThirdSingular) => Some("estuvo"),
        ("estar", EsPreteritoIndefinido, FirstPlural) => Some("estuvimos"),
        ("estar", EsPreteritoIndefinido, ThirdPlural) => Some("estuvieron"),
        ("estar", EsImperativoAfirmativo, SecondSingular) => Some("está"),
        ("estar", EsImperativoAfirmativo, ThirdSingular) => Some("esté"),
        ("estar", EsImperativoAfirmativo, ThirdPlural) => Some("estén"),

        ("tener", EsPresenteIndicativo, FirstSingular) => Some("tengo"),
        ("tener", EsPresenteIndicativo, SecondSingular) => Some("tienes"),
        ("tener", EsPresenteIndicativo, ThirdSingular) => Some("tiene"),
        ("tener", EsPresenteIndicativo, ThirdPlural) => Some("tienen"),
        ("tener", EsPreteritoIndefinido, FirstSingular) => Some("tuve"),
        ("tener", EsPreteritoIndefinido, SecondSingular) => Some("tuviste"),
        ("tener", EsPreteritoIndefinido, ThirdSingular) => Some("tuvo"),
        ("tener", EsPreteritoIndefinido, FirstPlural) => Some("tuvimos"),
        ("tener", EsPreteritoIndefinido, ThirdPlural) => Some("tuvieron"),
        ("tener", EsFuturoSimple, FirstSingular) => Some("tendré"),
        ("tener", EsFuturoSimple, SecondSingular) => Some("tendrás"),
        ("tener", EsFuturoSimple, ThirdSingular) => Some("tendrá"),
        ("tener", EsFuturoSimple, FirstPlural) => Some("tendremos"),
        ("tener", EsFuturoSimple, ThirdPlural) => Some("tendrán"),
        ("tener", EsImperativoAfirmativo, SecondSingular) => Some("ten"),
        ("tener", EsImperativoAfirmativo, ThirdSingular) => Some("tenga"),
        ("tener", EsImperativoAfirmativo, ThirdPlural) => Some("tengan"),

        ("ir", EsPresenteIndicativo, FirstSingular) => Some("voy"),
        ("ir", EsPresenteIndicativo, SecondSingular) => Some("vas"),
        ("ir", EsPresenteIndicativo, ThirdSingular) => Some("va"),
        ("ir", EsPresenteIndicativo, FirstPlural) => Some("vamos"),
        ("ir", EsPresenteIndicativo, ThirdPlural) => Some("van"),
        ("ir", EsPreteritoIndefinido, FirstSingular) => Some("fui"),
        ("ir", EsPreteritoIndefinido, SecondSingular) => Some("fuiste"),
        ("ir", EsPreteritoIndefinido, ThirdSingular) => Some("fue"),
        ("ir", EsPreteritoIndefinido, FirstPlural) => Some("fuimos"),
        ("ir", EsPreteritoIndefinido, ThirdPlural) => Some("fueron"),
        ("ir", EsPreteritoImperfecto, FirstSingular) => Some("iba"),
        ("ir", EsPreteritoImperfecto, SecondSingular) => Some("ibas"),
        ("ir", EsPreteritoImperfecto, ThirdSingular) => Some("iba"),
        ("ir", EsPreteritoImperfecto, FirstPlural) => Some("íbamos"),
        ("ir", EsPreteritoImperfecto, ThirdPlural) => Some("iban"),
        ("ir", EsImperativoAfirmativo, SecondSingular) => Some("ve"),
        ("ir", EsImperativoAfirmativo, ThirdSingular) => Some("vaya"),
        ("ir", EsImperativoAfirmativo, ThirdPlural) => Some("vayan"),

        ("venir", EsPresenteIndicativo, FirstSingular) => Some("vengo"),
        ("venir", EsPresenteIndicativo, SecondSingular) => Some("vienes"),
        ("venir", EsPresenteIndicativo, ThirdSingular) => Some("viene"),
        ("venir", EsPresenteIndicativo, ThirdPlural) => Some("vienen"),
        ("venir", EsPreteritoIndefinido, FirstSingular) => Some("vine"),
        ("venir", EsPreteritoIndefinido, SecondSingular) => Some("viniste"),
        ("venir", EsPreteritoIndefinido, ThirdSingular) => Some("vino"),
        ("venir", EsPreteritoIndefinido, FirstPlural) => Some("vinimos"),
        ("venir", EsPreteritoIndefinido, ThirdPlural) => Some("vinieron"),
        ("venir", EsFuturoSimple, FirstSingular) => Some("vendré"),
        ("venir", EsFuturoSimple, SecondSingular) => Some("vendrás"),
        ("venir", EsFuturoSimple, ThirdSingular) => Some("vendrá"),
        ("venir", EsFuturoSimple, FirstPlural) => Some("vendremos"),
        ("venir", EsFuturoSimple, ThirdPlural) => Some("vendrán"),
        ("venir", EsImperativoAfirmativo, SecondSingular) => Some("ven"),
        ("venir", EsImperativoAfirmativo, ThirdSingular) => Some("venga"),
        ("venir", EsImperativoAfirmativo, ThirdPlural) => Some("vengan"),

        ("ver", EsPresenteIndicativo, FirstSingular) => Some("veo"),
        ("ver", EsPreteritoIndefinido, FirstSingular) => Some("vi"),
        ("ver", EsPreteritoIndefinido, ThirdSingular) => Some("vio"),
        ("ver", EsPreteritoImperfecto, FirstSingular) => Some("veía"),
        ("ver", EsPreteritoImperfecto, SecondSingular) => Some("veías"),
        ("ver", EsPreteritoImperfecto, ThirdSingular) => Some("veía"),
        ("ver", EsPreteritoImperfecto, FirstPlural) => Some("veíamos"),
        ("ver", EsPreteritoImperfecto, ThirdPlural) => Some("veían"),
        ("ver", EsImperativoAfirmativo, ThirdSingular) => Some("vea"),
        ("ver", EsImperativoAfirmativo, ThirdPlural) => Some("vean"),

        ("dar", EsPresenteIndicativo, FirstSingular) => Some("doy"),
        ("dar", EsPreteritoIndefinido, FirstSingular) => Some("di"),
        ("dar", EsPreteritoIndefinido, SecondSingular) => Some("diste"),
        ("dar", EsPreteritoIndefinido, ThirdSingular) => Some("dio"),
        ("dar", EsPreteritoIndefinido, FirstPlural) => Some("dimos"),
        ("dar", EsPreteritoIndefinido, ThirdPlural) => Some("dieron"),
        ("dar", EsImperativoAfirmativo, ThirdSingular) => Some("dé"),
        ("dar", EsImperativoAfirmativo, ThirdPlural) => Some("den"),

        ("poner", EsPresenteIndicativo, FirstSingular) => Some("pongo"),
        ("poner", EsPreteritoIndefinido, FirstSingular) => Some("puse"),
        ("poner", EsPreteritoIndefinido, SecondSingular) => Some("pusiste"),
        ("poner", EsPreteritoIndefinido, ThirdSingular) => Some("puso"),
        ("poner", EsPreteritoIndefinido, FirstPlural) => Some("pusimos"),
        ("poner", EsPreteritoIndefinido, ThirdPlural) => Some("pusieron"),
        ("poner", EsFuturoSimple, FirstSingular) => Some("pondré"),
        ("poner", EsFuturoSimple, SecondSingular) => Some("pondrás"),
        ("poner", EsFuturoSimple, ThirdSingular) => Some("pondrá"),
        ("poner", EsFuturoSimple, FirstPlural) => Some("pondremos"),
        ("poner", EsFuturoSimple, ThirdPlural) => Some("pondrán"),
        ("poner", EsImperativoAfirmativo, SecondSingular) => Some("pon"),
        ("poner", EsImperativoAfirmativo, ThirdSingular) => Some("ponga"),
        ("poner", EsImperativoAfirmativo, ThirdPlural) => Some("pongan"),

        ("hacer", EsPresenteIndicativo, FirstSingular) => Some("hago"),
        ("hacer", EsPreteritoIndefinido, FirstSingular) => Some("hice"),
        ("hacer", EsPreteritoIndefinido, SecondSingular) => Some("hiciste"),
        ("hacer", EsPreteritoIndefinido, ThirdSingular) => Some("hizo"),
        ("hacer", EsPreteritoIndefinido, FirstPlural) => Some("hicimos"),
        ("hacer", EsPreteritoIndefinido, ThirdPlural) => Some("hicieron"),
        ("hacer", EsFuturoSimple, FirstSingular) => Some("haré"),
        ("hacer", EsFuturoSimple, SecondSingular) => Some("harás"),
        ("hacer", EsFuturoSimple, ThirdSingular) => Some("hará"),
        ("hacer", EsFuturoSimple, FirstPlural) => Some("haremos"),
        ("hacer", EsFuturoSimple, ThirdPlural) => Some("harán"),
        ("hacer", EsImperativoAfirmativo, SecondSingular) => Some("haz"),
        ("hacer", EsImperativoAfirmativo, ThirdSingular) => Some("haga"),
        ("hacer", EsImperativoAfirmativo, ThirdPlural) => Some("hagan"),

        ("decir", EsPresenteIndicativo, FirstSingular) => Some("digo"),
        ("decir", EsPresenteIndicativo, SecondSingular) => Some("dices"),
        ("decir", EsPresenteIndicativo, ThirdSingular) => Some("dice"),
        ("decir", EsPresenteIndicativo, ThirdPlural) => Some("dicen"),
        ("decir", EsPreteritoIndefinido, FirstSingular) => Some("dije"),
        ("decir", EsPreteritoIndefinido, SecondSingular) => Some("dijiste"),
        ("decir", EsPreteritoIndefinido, ThirdSingular) => Some("dijo"),
        ("decir", EsPreteritoIndefinido, FirstPlural) => Some("dijimos"),
        ("decir", EsPreteritoIndefinido, ThirdPlural) => Some("dijeron"),
        ("decir", EsFuturoSimple, FirstSingular) => Some("diré"),
        ("decir", EsFuturoSimple, SecondSingular) => Some("dirás"),
        ("decir", EsFuturoSimple, ThirdSingular) => Some("dirá"),
        ("decir", EsFuturoSimple, FirstPlural) => Some("diremos"),
        ("decir", EsFuturoSimple, ThirdPlural) => Some("dirán"),
        ("decir", EsImperativoAfirmativo, SecondSingular) => Some("di"),
        ("decir", EsImperativoAfirmativo, ThirdSingular) => Some("diga"),
        ("decir", EsImperativoAfirmativo, ThirdPlural) => Some("digan"),

        ("traer", EsPresenteIndicativo, FirstSingular) => Some("traigo"),
        ("traer", EsPreteritoIndefinido, FirstSingular) => Some("traje"),
        ("traer", EsPreteritoIndefinido, SecondSingular) => Some("trajiste"),
        ("traer", EsPreteritoIndefinido, ThirdSingular) => Some("trajo"),
        ("traer", EsPreteritoIndefinido, FirstPlural) => Some("trajimos"),
        ("traer", EsPreteritoIndefinido, ThirdPlural) => Some("trajeron"),
        ("traer", EsImperativoAfirmativo, ThirdSingular) => Some("traiga"),
        ("traer", EsImperativoAfirmativo, ThirdPlural) => Some("traigan"),

        ("saber", EsPresenteIndicativo, FirstSingular) => Some("sé"),
        ("saber", EsPreteritoIndefinido, FirstSingular) => Some("supe"),
        ("saber", EsPreteritoIndefinido, SecondSingular) => Some("supiste"),
        ("saber", EsPreteritoIndefinido, ThirdSingular) => Some("supo"),
        ("saber", EsPreteritoIndefinido, FirstPlural) => Some("supimos"),
        ("saber", EsPreteritoIndefinido, ThirdPlural) => Some("supieron"),
        ("saber", EsFuturoSimple, FirstSingular) => Some("sabré"),
        ("saber", EsFuturoSimple, SecondSingular) => Some("sabrás"),
        ("saber", EsFuturoSimple, ThirdSingular) => Some("sabrá"),
        ("saber", EsFuturoSimple, FirstPlural) => Some("sabremos"),
        ("saber", EsFuturoSimple, ThirdPlural) => Some("sabrán"),
        ("saber", EsImperativoAfirmativo, ThirdSingular) => Some("sepa"),
        ("saber", EsImperativoAfirmativo, ThirdPlural) => Some("sepan"),

        ("poder", EsPresenteIndicativo, FirstSingular) => Some("puedo"),
        ("poder", EsPresenteIndicativo, SecondSingular) => Some("puedes"),
        ("poder", EsPresenteIndicativo, ThirdSingular) => Some("puede"),
        ("poder", EsPresenteIndicativo, ThirdPlural) => Some("pueden"),
        ("poder", EsPreteritoIndefinido, FirstSingular) => Some("pude"),
        ("poder", EsPreteritoIndefinido, SecondSingular) => Some("pudiste"),
        ("poder", EsPreteritoIndefinido, ThirdSingular) => Some("pudo"),
        ("poder", EsPreteritoIndefinido, FirstPlural) => Some("pudimos"),
        ("poder", EsPreteritoIndefinido, ThirdPlural) => Some("pudieron"),
        ("poder", EsFuturoSimple, FirstSingular) => Some("podré"),
        ("poder", EsFuturoSimple, SecondSingular) => Some("podrás"),
        ("poder", EsFuturoSimple, ThirdSingular) => Some("podrá"),
        ("poder", EsFuturoSimple, FirstPlural) => Some("podremos"),
        ("poder", EsFuturoSimple, ThirdPlural) => Some("podrán"),
        ("poder", EsImperativoAfirmativo, SecondSingular) => Some("puede"),
        ("poder", EsImperativoAfirmativo, ThirdSingular) => Some("pueda"),
        ("poder", EsImperativoAfirmativo, ThirdPlural) => Some("puedan"),

        ("querer", EsPresenteIndicativo, FirstSingular) => Some("quiero"),
        ("querer", EsPresenteIndicativo, SecondSingular) => Some("quieres"),
        ("querer", EsPresenteIndicativo, ThirdSingular) => Some("quiere"),
        ("querer", EsPresenteIndicativo, ThirdPlural) => Some("quieren"),
        ("querer", EsPreteritoIndefinido, FirstSingular) => Some("quise"),
        ("querer", EsPreteritoIndefinido, SecondSingular) => Some("quisiste"),
        ("querer", EsPreteritoIndefinido, ThirdSingular) => Some("quiso"),
        ("querer", EsPreteritoIndefinido, FirstPlural) => Some("quisimos"),
        ("querer", EsPreteritoIndefinido, ThirdPlural) => Some("quisieron"),
        ("querer", EsFuturoSimple, FirstSingular) => Some("querré"),
        ("querer", EsFuturoSimple, SecondSingular) => Some("querrás"),
        ("querer", EsFuturoSimple, ThirdSingular) => Some("querrá"),
        ("querer", EsFuturoSimple, FirstPlural) => Some("querremos"),
        ("querer", EsFuturoSimple, ThirdPlural) => Some("querrán"),
        ("querer", EsImperativoAfirmativo, SecondSingular) => Some("quiere"),
        ("querer", EsImperativoAfirmativo, ThirdSingular) => Some("quiera"),
        ("querer", EsImperativoAfirmativo, ThirdPlural) => Some("quieran"),

        ("haber", EsPresenteIndicativo, ThirdSingular) => Some("hay"),
        ("haber", EsPreteritoIndefinido, ThirdSingular) => Some("hubo"),
        ("haber", EsPreteritoImperfecto, ThirdSingular) => Some("había"),
        ("haber", EsFuturoSimple, ThirdSingular) => Some("habrá"),

        ("salir", EsPresenteIndicativo, FirstSingular) => Some("salgo"),
        ("salir", EsFuturoSimple, FirstSingular) => Some("saldré"),
        ("salir", EsFuturoSimple, SecondSingular) => Some("saldrás"),
        ("salir", EsFuturoSimple, ThirdSingular) => Some("saldrá"),
        ("salir", EsFuturoSimple, FirstPlural) => Some("saldremos"),
        ("salir", EsFuturoSimple, ThirdPlural) => Some("saldrán"),
        ("salir", EsImperativoAfirmativo, SecondSingular) => Some("sal"),
        ("salir", EsImperativoAfirmativo, ThirdSingular) => Some("salga"),
        ("salir", EsImperativoAfirmativo, ThirdPlural) => Some("salgan"),

        ("valer", EsPresenteIndicativo, FirstSingular) => Some("valgo"),
        ("valer", EsFuturoSimple, FirstSingular) => Some("valdré"),
        ("valer", EsFuturoSimple, SecondSingular) => Some("valdrás"),
        ("valer", EsFuturoSimple, ThirdSingular) => Some("valdrá"),
        ("valer", EsFuturoSimple, FirstPlural) => Some("valdremos"),
        ("valer", EsFuturoSimple, ThirdPlural) => Some("valdrán"),
        ("valer", EsImperativoAfirmativo, ThirdSingular) => Some("valga"),
        ("valer", EsImperativoAfirmativo, ThirdPlural) => Some("valgan"),

        ("oír", EsPresenteIndicativo, FirstSingular) => Some("oigo"),
        ("oír", EsPresenteIndicativo, SecondSingular) => Some("oyes"),
        ("oír", EsPresenteIndicativo, ThirdSingular) => Some("oye"),
        ("oír", EsPresenteIndicativo, FirstPlural) => Some("oímos"),
        ("oír", EsPresenteIndicativo, ThirdPlural) => Some("oyen"),
        ("oír", EsPreteritoIndefinido, FirstSingular) => Some("oí"),
        ("oír", EsPreteritoIndefinido, SecondSingular) => Some("oíste"),
        ("oír", EsPreteritoIndefinido, ThirdSingular) => Some("oyó"),
        ("oír", EsPreteritoIndefinido, FirstPlural) => Some("oímos"),
        ("oír", EsPreteritoIndefinido, ThirdPlural) => Some("oyeron"),
        ("oír", EsPreteritoImperfecto, FirstSingular) => Some("oía"),
        ("oír", EsPreteritoImperfecto, SecondSingular) => Some("oías"),
        ("oír", EsPreteritoImperfecto, ThirdSingular) => Some("oía"),
        ("oír", EsPreteritoImperfecto, FirstPlural) => Some("oíamos"),
        ("oír", EsPreteritoImperfecto, ThirdPlural) => Some("oían"),
        ("oír", EsFuturoSimple, FirstSingular) => Some("oiré"),
        ("oír", EsFuturoSimple, SecondSingular) => Some("oirás"),
        ("oír", EsFuturoSimple, ThirdSingular) => Some("oirá"),
        ("oír", EsFuturoSimple, FirstPlural) => Some("oiremos"),
        ("oír", EsFuturoSimple, ThirdPlural) => Some("oirán"),
        ("oír", EsImperativoAfirmativo, SecondSingular) => Some("oye"),
        ("oír", EsImperativoAfirmativo, ThirdSingular) => Some("oiga"),
        ("oír", EsImperativoAfirmativo, ThirdPlural) => Some("oigan"),

        ("caer", EsPresenteIndicativo, FirstSingular) => Some("caigo"),
        ("caer", EsPreteritoIndefinido, SecondSingular) => Some("caíste"),
        ("caer", EsPreteritoIndefinido, ThirdSingular) => Some("cayó"),
        ("caer", EsPreteritoIndefinido, FirstPlural) => Some("caímos"),
        ("caer", EsPreteritoIndefinido, ThirdPlural) => Some("cayeron"),
        ("caer", EsImperativoAfirmativo, ThirdSingular) => Some("caiga"),
        ("caer", EsImperativoAfirmativo, ThirdPlural) => Some("caigan"),

        ("andar", EsPreteritoIndefinido, FirstSingular) => Some("anduve"),
        ("andar", EsPreteritoIndefinido, SecondSingular) => Some("anduviste"),
        ("andar", EsPreteritoIndefinido, ThirdSingular) => Some("anduvo"),
        ("andar", EsPreteritoIndefinido, FirstPlural) => Some("anduvimos"),
        ("andar", EsPreteritoIndefinido, ThirdPlural) => Some("anduvieron"),

        ("jugar", EsPresenteIndicativo, FirstSingular) => Some("juego"),
        ("jugar", EsPresenteIndicativo, SecondSingular) => Some("juegas"),
        ("jugar", EsPresenteIndicativo, ThirdSingular) => Some("juega"),
        ("jugar", EsPresenteIndicativo, ThirdPlural) => Some("juegan"),
        ("jugar", EsImperativoAfirmativo, SecondSingular) => Some("juega"),
        ("jugar", EsImperativoAfirmativo, ThirdSingular) => Some("juegue"),
        ("jugar", EsImperativoAfirmativo, ThirdPlural) => Some("jueguen"),

        ("morir", EsPresenteIndicativo, FirstSingular) => Some("muero"),
        ("morir", EsPresenteIndicativo, SecondSingular) => Some("mueres"),
        ("morir", EsPresenteIndicativo, ThirdSingular) => Some("muere"),
        ("morir", EsPresenteIndicativo, ThirdPlural) => Some("mueren"),
        ("morir", EsPreteritoIndefinido, ThirdSingular) => Some("murió"),
        ("morir", EsPreteritoIndefinido, ThirdPlural) => Some("murieron"),
        ("morir", EsImperativoAfirmativo, SecondSingular) => Some("muere"),
        ("morir", EsImperativoAfirmativo, ThirdSingular) => Some("muera"),
        ("morir", EsImperativoAfirmativo, ThirdPlural) => Some("mueran"),

        ("reír", EsPresenteIndicativo, FirstSingular) => Some("río"),
        ("reír", EsPresenteIndicativo, SecondSingular) => Some("ríes"),
        ("reír", EsPresenteIndicativo, ThirdSingular) => Some("ríe"),
        ("reír", EsPresenteIndicativo, FirstPlural) => Some("reímos"),
        ("reír", EsPresenteIndicativo, ThirdPlural) => Some("ríen"),
        ("reír", EsPreteritoIndefinido, FirstSingular) => Some("reí"),
        ("reír", EsPreteritoIndefinido, SecondSingular) => Some("reíste"),
        ("reír", EsPreteritoIndefinido, ThirdSingular) => Some("rio"),
        ("reír", EsPreteritoIndefinido, FirstPlural) => Some("reímos"),
        ("reír", EsPreteritoIndefinido, ThirdPlural) => Some("rieron"),
        ("reír", EsPreteritoImperfecto, FirstSingular) => Some("reía"),
        ("reír", EsPreteritoImperfecto, SecondSingular) => Some("reías"),
        ("reír", EsPreteritoImperfecto, ThirdSingular) => Some("reía"),
        ("reír", EsPreteritoImperfecto, FirstPlural) => Some("reíamos"),
        ("reír", EsPreteritoImperfecto, ThirdPlural) => Some("reían"),
        ("reír", EsFuturoSimple, FirstSingular) => Some("reiré"),
        ("reír", EsFuturoSimple, SecondSingular) => Some("reirás"),
        ("reír", EsFuturoSimple, ThirdSingular) => Some("reirá"),
        ("reír", EsFuturoSimple, FirstPlural) => Some("reiremos"),
        ("reír", EsFuturoSimple, ThirdPlural) => Some("reirán"),
        ("reír", EsImperativoAfirmativo, SecondSingular) => Some("ríe"),
        ("reír", EsImperativoAfirmativo, ThirdSingular) => Some("ría"),
        ("reír", EsImperativoAfirmativo, ThirdPlural) => Some("rían"),

        ("sonreír", EsPresenteIndicativo, FirstSingular) => Some("sonrío"),
        ("sonreír", EsPresenteIndicativo, SecondSingular) => Some("sonríes"),
        ("sonreír", EsPresenteIndicativo, ThirdSingular) => Some("sonríe"),
        ("sonreír", EsPresenteIndicativo, FirstPlural) => Some("sonreímos"),
        ("sonreír", EsPresenteIndicativo, ThirdPlural) => Some("sonríen"),
        ("sonreír", EsPreteritoIndefinido, FirstSingular) => Some("sonreí"),
        ("sonreír", EsPreteritoIndefinido, SecondSingular) => Some("sonreíste"),
        ("sonreír", EsPreteritoIndefinido, ThirdSingular) => Some("sonrió"),
        ("sonreír", EsPreteritoIndefinido, FirstPlural) => Some("sonreímos"),
        ("sonreír", EsPreteritoIndefinido, ThirdPlural) => Some("sonrieron"),
        ("sonreír", EsPreteritoImperfecto, FirstSingular) => Some("sonreía"),
        ("sonreír", EsPreteritoImperfecto, SecondSingular) => Some("sonreías"),
        ("sonreír", EsPreteritoImperfecto, ThirdSingular) => Some("sonreía"),
        ("sonreír", EsPreteritoImperfecto, FirstPlural) => Some("sonreíamos"),
        ("sonreír", EsPreteritoImperfecto, ThirdPlural) => Some("sonreían"),
        ("sonreír", EsFuturoSimple, FirstSingular) => Some("sonreiré"),
        ("sonreír", EsFuturoSimple, SecondSingular) => Some("sonreirás"),
        ("sonreír", EsFuturoSimple, ThirdSingular) => Some("sonreirá"),
        ("sonreír", EsFuturoSimple, FirstPlural) => Some("sonreiremos"),
        ("sonreír", EsFuturoSimple, ThirdPlural) => Some("sonreirán"),
        ("sonreír", EsImperativoAfirmativo, SecondSingular) => Some("sonríe"),
        ("sonreír", EsImperativoAfirmativo, ThirdSingular) => Some("sonría"),
        ("sonreír", EsImperativoAfirmativo, ThirdPlural) => Some("sonrían"),

        _ => None,
    }
}

/// Generates all active ground-truth conjugation slots for a European Spanish verb.
pub fn generate_verb(spec: EsVerbSpec) -> GeneratedVerb {
    let base_infinitive = if spec.is_reflexive {
        spec.infinitive
            .strip_suffix("se")
            .expect("reflexive Spanish verb must end with se")
    } else {
        spec.infinitive
    };
    let stem_group = stem_group_of(base_infinitive);
    let mut conjugations = Vec::new();

    for &tense in TenseMood::SPANISH_A1_A2 {
        if spec.is_impersonal && tense.is_imperative() {
            continue;
        }
        // Impersonal `haber` is not used in `estar + gerundio` or `he habido` at A1-A2.
        if base_infinitive == "haber"
            && matches!(
                tense,
                TenseMood::EsEstarGerundio | TenseMood::EsPreteritoPerfectoCompuesto
            )
        {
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
                if tense.is_imperative() {
                    attach_es_imperative_enclitic(&base_form, person)
                } else {
                    attach_es_proclitic(&base_form, person)
                }
            } else {
                base_form
            };
            conjugations.push(GeneratedConjugation {
                tense,
                person,
                category,
                form: ConjugatedForm::new(&surface_form)
                    .expect("generated Spanish form must be valid"),
            });
        }
    }

    GeneratedVerb {
        language: Language::SpanishEs,
        infinitive: Infinitive::new(spec.infinitive)
            .expect("curated Spanish infinitive must be valid"),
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
    fn multiword_tenses_classify_by_target_verb_not_auxiliary() {
        let hablar = generate_verb(EsVerbSpec {
            infinitive: "hablar",
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: false,
            pattern: EsPattern::Regular,
        });
        for c in hablar.conjugations.iter().filter(|c| {
            matches!(
                c.tense,
                TenseMood::EsEstarGerundio | TenseMood::EsPreteritoPerfectoCompuesto
            )
        }) {
            assert_eq!(c.category, VerbCategory::RegularAr);
        }

        let dormir = generate_verb(EsVerbSpec {
            infinitive: "dormir",
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: false,
            pattern: EsPattern::IrOtoUeU,
        });
        let ger = dormir
            .conjugations
            .iter()
            .find(|c| {
                c.tense == TenseMood::EsEstarGerundio && c.person == PersonNumber::FirstSingular
            })
            .unwrap();
        assert_eq!(ger.form.as_str(), "estoy durmiendo");
        assert_eq!(ger.category, VerbCategory::RecurringIrregular);

        let escribir = generate_verb(EsVerbSpec {
            infinitive: "escribir",
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: false,
            pattern: EsPattern::IrregularParticiple("escrito"),
        });
        let perf = escribir
            .conjugations
            .iter()
            .find(|c| {
                c.tense == TenseMood::EsPreteritoPerfectoCompuesto
                    && c.person == PersonNumber::FirstSingular
            })
            .unwrap();
        assert_eq!(perf.form.as_str(), "he escrito");
        assert_eq!(perf.category, VerbCategory::NonRecurringIrregular);
    }

    #[test]
    fn reflexive_spanish_imperative_applies_accent_rules() {
        let levantarse = generate_verb(EsVerbSpec {
            infinitive: "levantarse",
            cefr_level: CefrLevel::A1,
            is_reflexive: true,
            is_impersonal: false,
            pattern: EsPattern::Regular,
        });
        fn find(v: &GeneratedVerb, tense: TenseMood, person: PersonNumber) -> &str {
            v.conjugations
                .iter()
                .find(|c| c.tense == tense && c.person == person)
                .unwrap()
                .form
                .as_str()
        }
        assert_eq!(
            find(
                &levantarse,
                TenseMood::EsImperativoAfirmativo,
                PersonNumber::SecondSingular
            ),
            "levántate"
        );
        assert_eq!(
            find(
                &levantarse,
                TenseMood::EsImperativoAfirmativo,
                PersonNumber::ThirdSingular
            ),
            "levántese"
        );
        assert_eq!(
            find(
                &levantarse,
                TenseMood::EsImperativoAfirmativo,
                PersonNumber::ThirdPlural
            ),
            "levántense"
        );
        assert_eq!(
            find(
                &levantarse,
                TenseMood::EsEstarGerundio,
                PersonNumber::FirstSingular
            ),
            "me estoy levantando"
        );

        let irse = generate_verb(EsVerbSpec {
            infinitive: "irse",
            cefr_level: CefrLevel::A1,
            is_reflexive: true,
            is_impersonal: false,
            pattern: EsPattern::Irregular("ir"),
        });
        assert_eq!(
            find(
                &irse,
                TenseMood::EsImperativoAfirmativo,
                PersonNumber::SecondSingular
            ),
            "vete"
        );
        assert_eq!(
            find(
                &irse,
                TenseMood::EsImperativoAfirmativo,
                PersonNumber::ThirdSingular
            ),
            "váyase"
        );
    }

    #[test]
    fn post_2010_rae_monosyllables_have_no_accent() {
        let reir = generate_verb(EsVerbSpec {
            infinitive: "reír",
            cefr_level: CefrLevel::A2,
            is_reflexive: false,
            is_impersonal: false,
            pattern: EsPattern::Irregular("reír"),
        });
        let rio = reir
            .conjugations
            .iter()
            .find(|c| {
                c.tense == TenseMood::EsPreteritoIndefinido
                    && c.person == PersonNumber::ThirdSingular
            })
            .unwrap();
        assert_eq!(rio.form.as_str(), "rio");
    }
}
