mod context;
mod dataset;
mod db;
mod domain;
mod grader;
mod migrations;
mod morphology;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::domain::{CefrLevel, ConjugatedForm, Language, QuestionMode, Seed, VerbCategory};
use crate::grader::{GradeOutcome, grade_answer};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        },
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("export-dataset") => {
            let verbs = dataset::build_ground_truth();
            let exported = dataset::export_ground_truth(&verbs);
            let json = serde_json::to_string_pretty(&exported)
                .map_err(|e| format!("failed to serialize dataset: {e}"))?;
            if let Some(out_path) = args.get(1) {
                fs::write(out_path, json)
                    .map_err(|e| format!("failed to write {out_path}: {e}"))?;
            } else {
                println!("{json}");
            }
            Ok(())
        },
        Some("seed-db") => {
            let Some(db_path) = args.get(1) else {
                return Err("usage: practice-language seed-db <sqlite-path>".into());
            };
            let path = PathBuf::from(db_path);
            let verbs = dataset::build_ground_truth();
            let context_questions = context::load_embedded_context_questions(&verbs)?;
            let mut database =
                db::Database::open(&path).map_err(|e| format!("failed to open database: {e}"))?;
            database
                .seed_ground_truth(&verbs)
                .map_err(|e| format!("failed to seed ground truth: {e}"))?;
            let counts = database
                .seed_context_questions(&context_questions)
                .map_err(|e| format!("failed to seed context questions: {e}"))?;
            if !database
                .foreign_key_check_ok()
                .map_err(|e| format!("foreign key check error: {e}"))?
            {
                return Err("PRAGMA foreign_key_check reported violations".into());
            }
            database
                .verify_domain_integrity()
                .map_err(|e| format!("domain integrity check failed: {e}"))?;
            println!(
                "seeded {} verbs, {} conjugations, {} mode={} questions, {} mode={} questions",
                counts.verbs,
                counts.conjugations,
                counts.without_context_questions,
                QuestionMode::WithoutContext.id(),
                counts.with_context_questions,
                QuestionMode::WithContext.id(),
            );
            Ok(())
        },
        Some("verify-context") => {
            let verbs = dataset::build_ground_truth();
            let specs: Vec<context::ContextQuestionSpec> = if let Some(path) = args.get(1) {
                let raw =
                    fs::read_to_string(path).map_err(|e| format!("failed to read {path}: {e}"))?;
                serde_json::from_str(&raw).map_err(|e| format!("failed to parse {path}: {e}"))?
            } else {
                serde_json::from_str(context::EMBEDDED_CONTEXT_JSON)
                    .map_err(|e| format!("failed to parse embedded context dataset: {e}"))?
            };
            let verifier = context::ContextVerifier::new(&verbs);
            let mut failures = 0usize;
            for (idx, spec) in specs.iter().enumerate() {
                if let Err(err) = verifier.verify_one(spec) {
                    eprintln!(
                        "  [#{idx}] {:?} {} {:?} {:?}: {err}",
                        spec.language,
                        spec.infinitive.as_str(),
                        spec.tense,
                        spec.person
                    );
                    failures += 1;
                }
            }
            if failures > 0 {
                return Err(format!(
                    "{failures} context question(s) failed verification"
                ));
            }
            let verified = verifier
                .verify_all(&specs)
                .map_err(|e| format!("verification failed: {e}"))?;
            println!("verified {} with-context questions", verified.len());
            Ok(())
        },
        Some("stats") => {
            let verbs = dataset::build_ground_truth();
            for &lang in &Language::ALL {
                let a1 = verbs
                    .iter()
                    .filter(|v| v.language == lang && v.cefr_level.is_within(CefrLevel::A1))
                    .count();
                let a2 = verbs
                    .iter()
                    .filter(|v| v.language == lang && v.cefr_level.is_within(CefrLevel::A2))
                    .count();
                println!("{} (A1: {a1}, A1+A2: {a2})", lang.bcp47_code());
                for &tense in lang.tenses() {
                    let slots: Vec<String> = tense
                        .active_persons()
                        .iter()
                        .filter_map(|p| p.prompt(tense))
                        .map(|p| format!("{} ({})", p.pronoun, p.grammatical_label))
                        .collect();
                    let counts: Vec<usize> = VerbCategory::ALL
                        .iter()
                        .map(|&cat| {
                            verbs
                                .iter()
                                .filter(|v| v.language == lang)
                                .flat_map(|v| &v.conjugations)
                                .filter(|c| c.tense == tense && c.category == cat)
                                .count()
                        })
                        .collect();
                    println!(
                        "  {} [{} slots]: {:?}",
                        tense.native_name(),
                        slots.len(),
                        counts
                    );
                }
            }
            Ok(())
        },
        Some("grade") => {
            let (Some(expected), Some(submitted)) = (args.get(1), args.get(2)) else {
                return Err(
                    "usage: practice-language grade <expected> <submitted> [--ignore-accents]"
                        .into(),
                );
            };
            let ignore_accents = args.get(3).map(String::as_str) == Some("--ignore-accents");
            let form =
                ConjugatedForm::new(expected).map_err(|e| format!("invalid expected form: {e}"))?;
            match grade_answer(&form, submitted, ignore_accents) {
                GradeOutcome::Correct => println!("correct"),
                GradeOutcome::Incorrect => println!("incorrect"),
            }
            Ok(())
        },
        Some("parse-seed") => {
            let raw = args.get(1).map(String::as_str).unwrap_or("");
            match Seed::parse_optional(raw) {
                Some(seed) => println!("{}", seed.get()),
                None => println!("random"),
            }
            Ok(())
        },
        _ => {
            println!(
                "practice-language: use `export-dataset [out.json]`, `seed-db <sqlite-path>`, `stats`, `grade`, or `parse-seed`"
            );
            Ok(())
        },
    }
}
