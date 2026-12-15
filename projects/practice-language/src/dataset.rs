use serde::Serialize;

use crate::domain::{CefrLevel, Language, PersonNumber, StemGroup, TenseMood, VerbCategory};
use crate::morphology::GeneratedVerb;
use crate::morphology::portuguese::{self, PtPattern, PtVerbSpec};
use crate::morphology::spanish::{self, EsPattern, EsVerbSpec};

/// Serializable ground-truth dataset exported for offline auditing and
/// downstream with-context question generation.
#[derive(Debug, Clone, Serialize)]
pub struct ExportedDataset {
    pub schema_version: u32,
    pub verbs: Vec<ExportedVerb>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportedVerb {
    pub language: Language,
    pub infinitive: String,
    pub cefr_level: CefrLevel,
    pub stem_group: StemGroup,
    pub is_reflexive: bool,
    pub conjugations: Vec<ExportedConjugation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportedConjugation {
    pub tense: TenseMood,
    pub person: PersonNumber,
    pub category: VerbCategory,
    pub form: String,
}

/// Builds the complete A1–A2 ground-truth dataset for European Portuguese
/// (`pt-PT`) and European Spanish (`es-ES`).
pub fn build_ground_truth() -> Vec<GeneratedVerb> {
    let mut verbs = Vec::with_capacity(PT_A1_A2.len() + ES_A1_A2.len());
    for &spec in PT_A1_A2 {
        verbs.push(portuguese::generate_verb(spec));
    }
    for &spec in ES_A1_A2 {
        verbs.push(spanish::generate_verb(spec));
    }
    verbs
}

/// Converts generated verbs into the deterministic JSON export structure.
pub fn export_ground_truth(verbs: &[GeneratedVerb]) -> ExportedDataset {
    ExportedDataset {
        schema_version: 1,
        verbs: verbs
            .iter()
            .map(|v| ExportedVerb {
                language: v.language,
                infinitive: v.infinitive.as_str().to_owned(),
                cefr_level: v.cefr_level,
                stem_group: v.stem_group,
                is_reflexive: v.is_reflexive,
                conjugations: v
                    .conjugations
                    .iter()
                    .map(|c| ExportedConjugation {
                        tense: c.tense,
                        person: c.person,
                        category: c.category,
                        form: c.form.as_str().to_owned(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

const fn pt(infinitive: &'static str, cefr_level: CefrLevel, pattern: PtPattern) -> PtVerbSpec {
    PtVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: false,
        is_impersonal: false,
        pattern,
    }
}

const fn pt_refl(
    infinitive: &'static str,
    cefr_level: CefrLevel,
    pattern: PtPattern,
) -> PtVerbSpec {
    PtVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: true,
        is_impersonal: false,
        pattern,
    }
}

const fn pt_imp(infinitive: &'static str, cefr_level: CefrLevel, pattern: PtPattern) -> PtVerbSpec {
    PtVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: false,
        is_impersonal: true,
        pattern,
    }
}

const fn es(infinitive: &'static str, cefr_level: CefrLevel, pattern: EsPattern) -> EsVerbSpec {
    EsVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: false,
        is_impersonal: false,
        pattern,
    }
}

const fn es_refl(
    infinitive: &'static str,
    cefr_level: CefrLevel,
    pattern: EsPattern,
) -> EsVerbSpec {
    EsVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: true,
        is_impersonal: false,
        pattern,
    }
}

const fn es_imp(infinitive: &'static str, cefr_level: CefrLevel, pattern: EsPattern) -> EsVerbSpec {
    EsVerbSpec {
        infinitive,
        cefr_level,
        is_reflexive: false,
        is_impersonal: true,
        pattern,
    }
}

/// Curated CEFR A1–A2 European Portuguese (`pt-PT`, AO90) verb inventory
/// anchored on Referencial Camões PLE.
const PT_A1_A2: &[PtVerbSpec] = &[
    // --- A1 regular -ar (and orthographic recurring -gar/-car/-çar) ---
    pt("falar", CefrLevel::A1, PtPattern::Regular),
    pt("trabalhar", CefrLevel::A1, PtPattern::Regular),
    pt("estudar", CefrLevel::A1, PtPattern::Regular),
    pt("morar", CefrLevel::A1, PtPattern::Regular),
    pt("gostar", CefrLevel::A1, PtPattern::Regular),
    pt("comprar", CefrLevel::A1, PtPattern::Regular),
    pt("ajudar", CefrLevel::A1, PtPattern::Regular),
    pt("andar", CefrLevel::A1, PtPattern::Regular),
    pt("cantar", CefrLevel::A1, PtPattern::Regular),
    pt("cozinhar", CefrLevel::A1, PtPattern::Regular),
    pt("entrar", CefrLevel::A1, PtPattern::Regular),
    pt("esperar", CefrLevel::A1, PtPattern::Regular),
    pt("escutar", CefrLevel::A1, PtPattern::Regular),
    pt("fechar", CefrLevel::A1, PtPattern::Regular),
    pt("jantar", CefrLevel::A1, PtPattern::Regular),
    pt("lavar", CefrLevel::A1, PtPattern::Regular),
    pt("levar", CefrLevel::A1, PtPattern::Regular),
    pt("limpar", CefrLevel::A1, PtPattern::Regular),
    pt("olhar", CefrLevel::A1, PtPattern::Regular),
    pt("parar", CefrLevel::A1, PtPattern::Regular),
    pt("passar", CefrLevel::A1, PtPattern::Regular),
    pt("perguntar", CefrLevel::A1, PtPattern::Regular),
    pt("precisar", CefrLevel::A1, PtPattern::Regular),
    pt("procurar", CefrLevel::A1, PtPattern::Regular),
    pt("terminar", CefrLevel::A1, PtPattern::Regular),
    pt("tomar", CefrLevel::A1, PtPattern::Regular),
    pt("usar", CefrLevel::A1, PtPattern::Regular),
    pt("viajar", CefrLevel::A1, PtPattern::Regular),
    pt("visitar", CefrLevel::A1, PtPattern::Regular),
    pt("voltar", CefrLevel::A1, PtPattern::Regular),
    pt("pagar", CefrLevel::A1, PtPattern::Regular),
    pt("chegar", CefrLevel::A1, PtPattern::Regular),
    pt("jogar", CefrLevel::A1, PtPattern::Regular),
    pt("ligar", CefrLevel::A1, PtPattern::Regular),
    pt("ficar", CefrLevel::A1, PtPattern::Regular),
    pt("tocar", CefrLevel::A1, PtPattern::Regular),
    pt("começar", CefrLevel::A1, PtPattern::Regular),
    pt("almoçar", CefrLevel::A1, PtPattern::Regular),
    pt("dançar", CefrLevel::A1, PtPattern::Regular),
    // --- A1 regular -er (and orthographic -cer) ---
    pt("comer", CefrLevel::A1, PtPattern::Regular),
    pt("beber", CefrLevel::A1, PtPattern::Regular),
    pt("viver", CefrLevel::A1, PtPattern::Regular),
    pt("escrever", CefrLevel::A1, PtPattern::Regular),
    pt("aprender", CefrLevel::A1, PtPattern::Regular),
    pt("compreender", CefrLevel::A1, PtPattern::Regular),
    pt("correr", CefrLevel::A1, PtPattern::Regular),
    pt("entender", CefrLevel::A1, PtPattern::Regular),
    pt("receber", CefrLevel::A1, PtPattern::Regular),
    pt("responder", CefrLevel::A1, PtPattern::Regular),
    pt("vender", CefrLevel::A1, PtPattern::Regular),
    pt("conhecer", CefrLevel::A1, PtPattern::Regular),
    pt("esquecer", CefrLevel::A1, PtPattern::Regular),
    // --- A1 regular -ir and recurring -ir ---
    pt("abrir", CefrLevel::A1, PtPattern::Regular),
    pt("partir", CefrLevel::A1, PtPattern::Regular),
    pt("assistir", CefrLevel::A1, PtPattern::Regular),
    pt("decidir", CefrLevel::A1, PtPattern::Regular),
    pt("dividir", CefrLevel::A1, PtPattern::Regular),
    pt("dormir", CefrLevel::A1, PtPattern::IrOtoU),
    pt("preferir", CefrLevel::A1, PtPattern::IrEtoI),
    pt("sentir", CefrLevel::A1, PtPattern::IrEtoI),
    pt("repetir", CefrLevel::A1, PtPattern::IrEtoI),
    pt("servir", CefrLevel::A1, PtPattern::IrEtoI),
    pt("subir", CefrLevel::A1, PtPattern::IrUtoO),
    pt("sair", CefrLevel::A1, PtPattern::Air),
    // --- A1 non-recurring irregular ---
    pt("ser", CefrLevel::A1, PtPattern::Irregular("ser")),
    pt("estar", CefrLevel::A1, PtPattern::Irregular("estar")),
    pt("ter", CefrLevel::A1, PtPattern::Irregular("ter")),
    pt("ir", CefrLevel::A1, PtPattern::Irregular("ir")),
    pt("vir", CefrLevel::A1, PtPattern::Irregular("vir")),
    pt("ver", CefrLevel::A1, PtPattern::Irregular("ver")),
    pt("dar", CefrLevel::A1, PtPattern::Irregular("dar")),
    pt("fazer", CefrLevel::A1, PtPattern::Irregular("fazer")),
    pt("dizer", CefrLevel::A1, PtPattern::Irregular("dizer")),
    pt("poder", CefrLevel::A1, PtPattern::Irregular("poder")),
    pt("querer", CefrLevel::A1, PtPattern::Irregular("querer")),
    pt("saber", CefrLevel::A1, PtPattern::Irregular("saber")),
    pt("pôr", CefrLevel::A1, PtPattern::Irregular("pôr")),
    pt("ler", CefrLevel::A1, PtPattern::Irregular("ler")),
    pt("ouvir", CefrLevel::A1, PtPattern::Irregular("ouvir")),
    pt("pedir", CefrLevel::A1, PtPattern::Irregular("pedir")),
    pt("trazer", CefrLevel::A1, PtPattern::Irregular("trazer")),
    // --- A1 reflexive and impersonal ---
    pt_refl("chamar-se", CefrLevel::A1, PtPattern::Regular),
    pt_refl("levantar-se", CefrLevel::A1, PtPattern::Regular),
    pt_refl("deitar-se", CefrLevel::A1, PtPattern::Regular),
    pt_refl("sentar-se", CefrLevel::A1, PtPattern::Regular),
    pt_refl("lavar-se", CefrLevel::A1, PtPattern::Regular),
    pt_refl("vestir-se", CefrLevel::A1, PtPattern::IrEtoI),
    pt_imp("chover", CefrLevel::A1, PtPattern::Regular),
    pt_imp("nevar", CefrLevel::A1, PtPattern::Regular),
    pt_imp("haver", CefrLevel::A1, PtPattern::Irregular("haver")),
    // --- A2 verbs ---
    pt("aceitar", CefrLevel::A2, PtPattern::Regular),
    pt("achar", CefrLevel::A2, PtPattern::Regular),
    pt("acordar", CefrLevel::A2, PtPattern::Regular),
    pt("alugar", CefrLevel::A2, PtPattern::Regular),
    pt("apagar", CefrLevel::A2, PtPattern::Regular),
    pt("aproveitar", CefrLevel::A2, PtPattern::Regular),
    pt("arrumar", CefrLevel::A2, PtPattern::Regular),
    pt("brincar", CefrLevel::A2, PtPattern::Regular),
    pt("buscar", CefrLevel::A2, PtPattern::Regular),
    pt("caminhar", CefrLevel::A2, PtPattern::Regular),
    pt("contar", CefrLevel::A2, PtPattern::Regular),
    pt("continuar", CefrLevel::A2, PtPattern::Regular),
    pt("convidar", CefrLevel::A2, PtPattern::Regular),
    pt("cortar", CefrLevel::A2, PtPattern::Regular),
    pt("custar", CefrLevel::A2, PtPattern::Regular),
    pt("deixar", CefrLevel::A2, PtPattern::Regular),
    pt("descansar", CefrLevel::A2, PtPattern::Regular),
    pt("desejar", CefrLevel::A2, PtPattern::Regular),
    pt("encontrar", CefrLevel::A2, PtPattern::Regular),
    pt("ensinar", CefrLevel::A2, PtPattern::Regular),
    pt("enviar", CefrLevel::A2, PtPattern::Regular),
    pt("explicar", CefrLevel::A2, PtPattern::Regular),
    pt("ganhar", CefrLevel::A2, PtPattern::Regular),
    pt("gastar", CefrLevel::A2, PtPattern::Regular),
    pt("guardar", CefrLevel::A2, PtPattern::Regular),
    pt("mandar", CefrLevel::A2, PtPattern::Regular),
    pt("marcar", CefrLevel::A2, PtPattern::Regular),
    pt("mostrar", CefrLevel::A2, PtPattern::Regular),
    pt("mudar", CefrLevel::A2, PtPattern::Regular),
    pt("nadar", CefrLevel::A2, PtPattern::Regular),
    pt("pensar", CefrLevel::A2, PtPattern::Regular),
    pt("preparar", CefrLevel::A2, PtPattern::Regular),
    pt("sonhar", CefrLevel::A2, PtPattern::Regular),
    pt("telefonar", CefrLevel::A2, PtPattern::Regular),
    pt("tentar", CefrLevel::A2, PtPattern::Regular),
    pt("tirar", CefrLevel::A2, PtPattern::Regular),
    pt("trocar", CefrLevel::A2, PtPattern::Regular),
    pt("passear", CefrLevel::A2, PtPattern::Ear),
    pt("cear", CefrLevel::A2, PtPattern::Ear),
    pt("odiar", CefrLevel::A2, PtPattern::IarToEio),
    pt("escolher", CefrLevel::A2, PtPattern::Regular),
    pt("encher", CefrLevel::A2, PtPattern::Regular),
    pt("morrer", CefrLevel::A2, PtPattern::Regular),
    pt("prometer", CefrLevel::A2, PtPattern::Regular),
    pt("resolver", CefrLevel::A2, PtPattern::Regular),
    pt("agradecer", CefrLevel::A2, PtPattern::Regular),
    pt("aparecer", CefrLevel::A2, PtPattern::Regular),
    pt("crescer", CefrLevel::A2, PtPattern::Regular),
    pt("descer", CefrLevel::A2, PtPattern::Regular),
    pt("nascer", CefrLevel::A2, PtPattern::Regular),
    pt("oferecer", CefrLevel::A2, PtPattern::Regular),
    pt("parecer", CefrLevel::A2, PtPattern::Regular),
    pt("proteger", CefrLevel::A2, PtPattern::Regular),
    pt("perder", CefrLevel::A2, PtPattern::Irregular("perder")),
    pt("crer", CefrLevel::A2, PtPattern::Irregular("crer")),
    pt("valer", CefrLevel::A2, PtPattern::Irregular("valer")),
    pt("caber", CefrLevel::A2, PtPattern::Irregular("caber")),
    pt("manter", CefrLevel::A2, PtPattern::Irregular("manter")),
    pt("desistir", CefrLevel::A2, PtPattern::Regular),
    pt("existir", CefrLevel::A2, PtPattern::Regular),
    pt("permitir", CefrLevel::A2, PtPattern::Regular),
    pt("dirigir", CefrLevel::A2, PtPattern::Regular),
    pt("seguir", CefrLevel::A2, PtPattern::IrEtoI),
    pt("conseguir", CefrLevel::A2, PtPattern::IrEtoI),
    pt("mentir", CefrLevel::A2, PtPattern::IrEtoI),
    pt("sugerir", CefrLevel::A2, PtPattern::IrEtoI),
    pt("cobrir", CefrLevel::A2, PtPattern::IrOtoU),
    pt("descobrir", CefrLevel::A2, PtPattern::IrOtoU),
    pt("fugir", CefrLevel::A2, PtPattern::IrUtoO),
    pt("cair", CefrLevel::A2, PtPattern::Air),
    pt("conduzir", CefrLevel::A2, PtPattern::Uzir),
    pt("produzir", CefrLevel::A2, PtPattern::Uzir),
    pt("traduzir", CefrLevel::A2, PtPattern::Uzir),
    pt("incluir", CefrLevel::A2, PtPattern::Uir),
    pt("construir", CefrLevel::A2, PtPattern::UirToOi),
    pt("rir", CefrLevel::A2, PtPattern::Irregular("rir")),
    pt("sorrir", CefrLevel::A2, PtPattern::Irregular("sorrir")),
    pt_refl("lembrar-se", CefrLevel::A2, PtPattern::Regular),
    pt_refl("esquecer-se", CefrLevel::A2, PtPattern::Regular),
    pt_refl("preocupar-se", CefrLevel::A2, PtPattern::Regular),
    pt_refl("casar-se", CefrLevel::A2, PtPattern::Regular),
    pt_refl("sentir-se", CefrLevel::A2, PtPattern::IrEtoI),
    pt_refl("divertir-se", CefrLevel::A2, PtPattern::IrEtoI),
    pt_refl(
        "despedir-se",
        CefrLevel::A2,
        PtPattern::Irregular("despedir"),
    ),
];

/// Curated CEFR A1–A2 European Spanish (`es-ES`, post-2010 RAE) verb inventory
/// anchored on Plan Curricular del Instituto Cervantes (PCIC).
const ES_A1_A2: &[EsVerbSpec] = &[
    // --- A1 regular -ar (and orthographic -gar/-car/-zar) ---
    es("hablar", CefrLevel::A1, EsPattern::Regular),
    es("trabajar", CefrLevel::A1, EsPattern::Regular),
    es("estudiar", CefrLevel::A1, EsPattern::Regular),
    es("comprar", CefrLevel::A1, EsPattern::Regular),
    es("ayudar", CefrLevel::A1, EsPattern::Regular),
    es("bailar", CefrLevel::A1, EsPattern::Regular),
    es("caminar", CefrLevel::A1, EsPattern::Regular),
    es("cantar", CefrLevel::A1, EsPattern::Regular),
    es("cenar", CefrLevel::A1, EsPattern::Regular),
    es("cocinar", CefrLevel::A1, EsPattern::Regular),
    es("desayunar", CefrLevel::A1, EsPattern::Regular),
    es("entrar", CefrLevel::A1, EsPattern::Regular),
    es("escuchar", CefrLevel::A1, EsPattern::Regular),
    es("esperar", CefrLevel::A1, EsPattern::Regular),
    es("gustar", CefrLevel::A1, EsPattern::Regular),
    es("limpiar", CefrLevel::A1, EsPattern::Regular),
    es("llamar", CefrLevel::A1, EsPattern::Regular),
    es("llevar", CefrLevel::A1, EsPattern::Regular),
    es("mirar", CefrLevel::A1, EsPattern::Regular),
    es("necesitar", CefrLevel::A1, EsPattern::Regular),
    es("pasar", CefrLevel::A1, EsPattern::Regular),
    es("preguntar", CefrLevel::A1, EsPattern::Regular),
    es("terminar", CefrLevel::A1, EsPattern::Regular),
    es("tomar", CefrLevel::A1, EsPattern::Regular),
    es("usar", CefrLevel::A1, EsPattern::Regular),
    es("viajar", CefrLevel::A1, EsPattern::Regular),
    es("visitar", CefrLevel::A1, EsPattern::Regular),
    es("pagar", CefrLevel::A1, EsPattern::Regular),
    es("llegar", CefrLevel::A1, EsPattern::Regular),
    es("buscar", CefrLevel::A1, EsPattern::Regular),
    es("tocar", CefrLevel::A1, EsPattern::Regular),
    es("empezar", CefrLevel::A1, EsPattern::BootEtoIe),
    es("pensar", CefrLevel::A1, EsPattern::BootEtoIe),
    es("cerrar", CefrLevel::A1, EsPattern::BootEtoIe),
    es("encontrar", CefrLevel::A1, EsPattern::BootOtoUe),
    es("costar", CefrLevel::A1, EsPattern::BootOtoUe),
    // --- A1 regular -er (and boot / -cer / -eer) ---
    es("comer", CefrLevel::A1, EsPattern::Regular),
    es("beber", CefrLevel::A1, EsPattern::Regular),
    es("aprender", CefrLevel::A1, EsPattern::Regular),
    es("comprender", CefrLevel::A1, EsPattern::Regular),
    es("correr", CefrLevel::A1, EsPattern::Regular),
    es("responder", CefrLevel::A1, EsPattern::Regular),
    es("vender", CefrLevel::A1, EsPattern::Regular),
    es("entender", CefrLevel::A1, EsPattern::BootEtoIe),
    es(
        "volver",
        CefrLevel::A1,
        EsPattern::BootOtoUeParticiple("vuelto"),
    ),
    es("conocer", CefrLevel::A1, EsPattern::CerCirZco),
    es("leer", CefrLevel::A1, EsPattern::Eer),
    // --- A1 regular -ir and recurring -ir ---
    es("vivir", CefrLevel::A1, EsPattern::Regular),
    es("subir", CefrLevel::A1, EsPattern::Regular),
    es("recibir", CefrLevel::A1, EsPattern::Regular),
    es("decidir", CefrLevel::A1, EsPattern::Regular),
    es(
        "abrir",
        CefrLevel::A1,
        EsPattern::IrregularParticiple("abierto"),
    ),
    es(
        "escribir",
        CefrLevel::A1,
        EsPattern::IrregularParticiple("escrito"),
    ),
    es("dormir", CefrLevel::A1, EsPattern::IrOtoUeU),
    es("pedir", CefrLevel::A1, EsPattern::IrEtoI),
    es("repetir", CefrLevel::A1, EsPattern::IrEtoI),
    es("preferir", CefrLevel::A1, EsPattern::IrEtoIeI),
    // --- A1 non-recurring irregular ---
    es("ser", CefrLevel::A1, EsPattern::Irregular("ser")),
    es("estar", CefrLevel::A1, EsPattern::Irregular("estar")),
    es("tener", CefrLevel::A1, EsPattern::Irregular("tener")),
    es("ir", CefrLevel::A1, EsPattern::Irregular("ir")),
    es("venir", CefrLevel::A1, EsPattern::Irregular("venir")),
    es("ver", CefrLevel::A1, EsPattern::Irregular("ver")),
    es("dar", CefrLevel::A1, EsPattern::Irregular("dar")),
    es("poner", CefrLevel::A1, EsPattern::Irregular("poner")),
    es("hacer", CefrLevel::A1, EsPattern::Irregular("hacer")),
    es("decir", CefrLevel::A1, EsPattern::Irregular("decir")),
    es("poder", CefrLevel::A1, EsPattern::Irregular("poder")),
    es("querer", CefrLevel::A1, EsPattern::Irregular("querer")),
    es("saber", CefrLevel::A1, EsPattern::Irregular("saber")),
    es("salir", CefrLevel::A1, EsPattern::Irregular("salir")),
    es("oír", CefrLevel::A1, EsPattern::Irregular("oír")),
    es("traer", CefrLevel::A1, EsPattern::Irregular("traer")),
    es("jugar", CefrLevel::A1, EsPattern::Irregular("jugar")),
    // --- A1 reflexive and impersonal ---
    es_refl("llamarse", CefrLevel::A1, EsPattern::Regular),
    es_refl("levantarse", CefrLevel::A1, EsPattern::Regular),
    es_refl("ducharse", CefrLevel::A1, EsPattern::Regular),
    es_refl("lavarse", CefrLevel::A1, EsPattern::Regular),
    es_refl("acostarse", CefrLevel::A1, EsPattern::BootOtoUe),
    es_refl("despertarse", CefrLevel::A1, EsPattern::BootEtoIe),
    es_refl("sentarse", CefrLevel::A1, EsPattern::BootEtoIe),
    es_refl("vestirse", CefrLevel::A1, EsPattern::IrEtoI),
    es_imp("llover", CefrLevel::A1, EsPattern::BootOtoUe),
    es_imp("nevar", CefrLevel::A1, EsPattern::BootEtoIe),
    es_imp("haber", CefrLevel::A1, EsPattern::Irregular("haber")),
    // --- A2 verbs ---
    es("aceptar", CefrLevel::A2, EsPattern::Regular),
    es("alquilar", CefrLevel::A2, EsPattern::Regular),
    es("apagar", CefrLevel::A2, EsPattern::Regular),
    es("aparcar", CefrLevel::A2, EsPattern::Regular),
    es("bajar", CefrLevel::A2, EsPattern::Regular),
    es("cambiar", CefrLevel::A2, EsPattern::Regular),
    es("contestar", CefrLevel::A2, EsPattern::Regular),
    es("cortar", CefrLevel::A2, EsPattern::Regular),
    es("cruzar", CefrLevel::A2, EsPattern::Regular),
    es("dejar", CefrLevel::A2, EsPattern::Regular),
    es("descansar", CefrLevel::A2, EsPattern::Regular),
    es("desear", CefrLevel::A2, EsPattern::Regular),
    es("enseñar", CefrLevel::A2, EsPattern::Regular),
    es("explicar", CefrLevel::A2, EsPattern::Regular),
    es("ganar", CefrLevel::A2, EsPattern::Regular),
    es("gastar", CefrLevel::A2, EsPattern::Regular),
    es("guardar", CefrLevel::A2, EsPattern::Regular),
    es("invitar", CefrLevel::A2, EsPattern::Regular),
    es("mandar", CefrLevel::A2, EsPattern::Regular),
    es("nadar", CefrLevel::A2, EsPattern::Regular),
    es("olvidar", CefrLevel::A2, EsPattern::Regular),
    es("organizar", CefrLevel::A2, EsPattern::Regular),
    es("parar", CefrLevel::A2, EsPattern::Regular),
    es("pasear", CefrLevel::A2, EsPattern::Regular),
    es("practicar", CefrLevel::A2, EsPattern::Regular),
    es("preparar", CefrLevel::A2, EsPattern::Regular),
    es("sacar", CefrLevel::A2, EsPattern::Regular),
    es("enviar", CefrLevel::A2, EsPattern::IarAccented),
    es("continuar", CefrLevel::A2, EsPattern::UarAccented),
    es("actuar", CefrLevel::A2, EsPattern::UarAccented),
    es("comenzar", CefrLevel::A2, EsPattern::BootEtoIe),
    es("recomendar", CefrLevel::A2, EsPattern::BootEtoIe),
    es("almorzar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("contar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("mostrar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("probar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("recordar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("soñar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("volar", CefrLevel::A2, EsPattern::BootOtoUe),
    es("deber", CefrLevel::A2, EsPattern::Regular),
    es("meter", CefrLevel::A2, EsPattern::Regular),
    es("prometer", CefrLevel::A2, EsPattern::Regular),
    es("coger", CefrLevel::A2, EsPattern::Regular),
    es("recoger", CefrLevel::A2, EsPattern::Regular),
    es("proteger", CefrLevel::A2, EsPattern::Regular),
    es("perder", CefrLevel::A2, EsPattern::BootEtoIe),
    es("encender", CefrLevel::A2, EsPattern::BootEtoIe),
    es("mover", CefrLevel::A2, EsPattern::BootOtoUe),
    es(
        "romper",
        CefrLevel::A2,
        EsPattern::IrregularParticiple("roto"),
    ),
    es(
        "devolver",
        CefrLevel::A2,
        EsPattern::BootOtoUeParticiple("devuelto"),
    ),
    es(
        "resolver",
        CefrLevel::A2,
        EsPattern::BootOtoUeParticiple("resuelto"),
    ),
    es("aparecer", CefrLevel::A2, EsPattern::CerCirZco),
    es("agradecer", CefrLevel::A2, EsPattern::CerCirZco),
    es("crecer", CefrLevel::A2, EsPattern::CerCirZco),
    es("nacer", CefrLevel::A2, EsPattern::CerCirZco),
    es("ofrecer", CefrLevel::A2, EsPattern::CerCirZco),
    es("parecer", CefrLevel::A2, EsPattern::CerCirZco),
    es("creer", CefrLevel::A2, EsPattern::Eer),
    es("caer", CefrLevel::A2, EsPattern::Irregular("caer")),
    es("valer", CefrLevel::A2, EsPattern::Irregular("valer")),
    es("andar", CefrLevel::A2, EsPattern::Irregular("andar")),
    es("compartir", CefrLevel::A2, EsPattern::Regular),
    es("existir", CefrLevel::A2, EsPattern::Regular),
    es("permitir", CefrLevel::A2, EsPattern::Regular),
    es("dirigir", CefrLevel::A2, EsPattern::Regular),
    es(
        "cubrir",
        CefrLevel::A2,
        EsPattern::IrregularParticiple("cubierto"),
    ),
    es(
        "descubrir",
        CefrLevel::A2,
        EsPattern::IrregularParticiple("descubierto"),
    ),
    es("sentir", CefrLevel::A2, EsPattern::IrEtoIeI),
    es("mentir", CefrLevel::A2, EsPattern::IrEtoIeI),
    es("servir", CefrLevel::A2, EsPattern::IrEtoI),
    es("seguir", CefrLevel::A2, EsPattern::IrEtoI),
    es("conseguir", CefrLevel::A2, EsPattern::IrEtoI),
    es("elegir", CefrLevel::A2, EsPattern::IrEtoI),
    es("medir", CefrLevel::A2, EsPattern::IrEtoI),
    es("conducir", CefrLevel::A2, EsPattern::Ducir),
    es("producir", CefrLevel::A2, EsPattern::Ducir),
    es("traducir", CefrLevel::A2, EsPattern::Ducir),
    es("construir", CefrLevel::A2, EsPattern::Uir),
    es("incluir", CefrLevel::A2, EsPattern::Uir),
    es("huir", CefrLevel::A2, EsPattern::Uir),
    es("morir", CefrLevel::A2, EsPattern::Irregular("morir")),
    es("reír", CefrLevel::A2, EsPattern::Irregular("reír")),
    es("sonreír", CefrLevel::A2, EsPattern::Irregular("sonreír")),
    es_refl("quedarse", CefrLevel::A2, EsPattern::Regular),
    es_refl("preocuparse", CefrLevel::A2, EsPattern::Regular),
    es_refl("olvidarse", CefrLevel::A2, EsPattern::Regular),
    es_refl("acordarse", CefrLevel::A2, EsPattern::BootOtoUe),
    es_refl("sentirse", CefrLevel::A2, EsPattern::IrEtoIeI),
    es_refl("divertirse", CefrLevel::A2, EsPattern::IrEtoIeI),
    es_refl("despedirse", CefrLevel::A2, EsPattern::IrEtoI),
    es_refl("ponerse", CefrLevel::A2, EsPattern::Irregular("poner")),
    es_refl("irse", CefrLevel::A2, EsPattern::Irregular("ir")),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::db::Database;

    #[test]
    fn curated_dataset_has_no_duplicate_infinitives() {
        let verbs = build_ground_truth();
        let mut seen = BTreeSet::new();
        for verb in &verbs {
            assert!(
                seen.insert((verb.language, verb.infinitive.as_str().to_owned())),
                "duplicate verb: {:?} {}",
                verb.language,
                verb.infinitive.as_str()
            );
        }
    }

    #[test]
    fn dataset_omits_mesoclisis_vos_vosotros_and_first_plural_imperative() {
        let verbs = build_ground_truth();
        for verb in &verbs {
            for conj in &verb.conjugations {
                if verb.language == Language::PortuguesePt && verb.is_reflexive {
                    assert_ne!(
                        conj.tense,
                        TenseMood::PtFuturoIndicativo,
                        "mesoclisis must be excluded: {}",
                        verb.infinitive.as_str()
                    );
                }
                if conj.tense.is_imperative() {
                    assert_ne!(conj.person, PersonNumber::FirstSingular);
                    assert_ne!(conj.person, PersonNumber::FirstPlural);
                }
            }
        }
    }

    #[test]
    fn seeding_database_is_idempotent_and_passes_foreign_key_check() {
        let verbs = build_ground_truth();
        let mut db = Database::open_in_memory().unwrap();

        let first = db.seed_ground_truth(&verbs).unwrap();
        let second = db.seed_ground_truth(&verbs).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.verbs, verbs.len());
        assert_eq!(first.conjugations, first.without_context_questions);
        assert!(first.conjugations > 5000);
        assert!(db.foreign_key_check_ok().unwrap());

        // Spot-check key specification requirements directly in SQLite.
        let (cat, form) = db
            .find_conjugation(
                Language::PortuguesePt,
                "pagar",
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::FirstSingular,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RecurringIrregular);
        assert_eq!(form.as_str(), "paguei");

        let (cat, form) = db
            .find_conjugation(
                Language::PortuguesePt,
                "pagar",
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::SecondSingular,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RegularAr);
        assert_eq!(form.as_str(), "pagaste");

        let (cat, form) = db
            .find_conjugation(
                Language::SpanishEs,
                "dormir",
                TenseMood::EsEstarGerundio,
                PersonNumber::ThirdSingular,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RecurringIrregular);
        assert_eq!(form.as_str(), "está durmiendo");

        // Verify AO90 construir 3pl and post-2010 RAE huir 1sg preterite + ír stem classification.
        let (cat, form) = db
            .find_conjugation(
                Language::PortuguesePt,
                "construir",
                TenseMood::PtPresenteIndicativo,
                PersonNumber::ThirdPlural,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RecurringIrregular);
        assert_eq!(form.as_str(), "constroem");

        let (cat, form) = db
            .find_conjugation(
                Language::SpanishEs,
                "huir",
                TenseMood::EsPreteritoIndefinido,
                PersonNumber::FirstSingular,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RecurringIrregular);
        assert_eq!(form.as_str(), "hui");

        let (cat, form) = db
            .find_conjugation(
                Language::SpanishEs,
                "oír",
                TenseMood::EsPreteritoImperfecto,
                PersonNumber::FirstSingular,
            )
            .unwrap()
            .unwrap();
        assert_eq!(cat, VerbCategory::RegularIr);
        assert_eq!(form.as_str(), "oía");

        db.verify_domain_integrity().unwrap();
    }

    #[test]
    fn database_persists_across_reopen_in_wal_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("practice.sqlite3");
        let verbs = build_ground_truth();

        let expected = {
            let mut db = Database::open(&path).unwrap();
            db.seed_ground_truth(&verbs).unwrap()
        };

        let reopened = Database::open(&path).unwrap();
        assert_eq!(reopened.reference_counts().unwrap(), expected);
        assert!(reopened.foreign_key_check_ok().unwrap());
    }
}
