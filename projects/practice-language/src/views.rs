use std::collections::BTreeMap;

use askama::Template;

use crate::domain::{Language, TenseMood, VerbCategory};

/// Server-side rendered landing page (`/`) listing available practice exercises.
#[derive(Template)]
#[template(path = "landing.html.j2", escape = "html")]
pub struct LandingTemplate;

/// Column header metadata rendered in the conjugation configurator table.
pub struct CategoryHeaderView {
    pub api_key: &'static str,
    pub label: &'static str,
}

/// One cell in the conjugation configurator matrix.
pub struct MatrixCellView {
    pub category_api_key: &'static str,
    pub available: usize,
}

/// One tense-mood row in the conjugation configurator matrix.
pub struct TenseRowView {
    pub tense_api_key: &'static str,
    pub native_name: &'static str,
    pub cells: Vec<MatrixCellView>,
}

/// Server-side rendered configurator, quiz, and review shell template.
#[derive(Template)]
#[template(path = "configurator.html.j2", escape = "html")]
pub struct ConfiguratorTemplate {
    pub page_title: String,
    pub selected_language_bcp47: &'static str,
    pub is_pt: bool,
    pub is_es: bool,
    pub categories: Vec<CategoryHeaderView>,
    pub tense_rows: Vec<TenseRowView>,
    pub total_matching: usize,
}

impl ConfiguratorTemplate {
    /// Builds the initial server-side rendered configurator view for
    /// `language` using active question availability counts.
    pub fn build(
        language: Language,
        availability: &BTreeMap<(TenseMood, VerbCategory), usize>,
    ) -> Self {
        let categories = VerbCategory::ALL
            .iter()
            .map(|&cat| CategoryHeaderView {
                api_key: cat.api_key(),
                label: cat.label(),
            })
            .collect();

        let mut total_matching = 0usize;
        let tense_rows = language
            .tenses()
            .iter()
            .map(|&tense| {
                let cells = VerbCategory::ALL
                    .iter()
                    .map(|&category| {
                        let available = availability.get(&(tense, category)).copied().unwrap_or(0);
                        total_matching += available;
                        MatrixCellView {
                            category_api_key: category.api_key(),
                            available,
                        }
                    })
                    .collect();
                TenseRowView {
                    tense_api_key: tense.api_key(),
                    native_name: tense.native_name(),
                    cells,
                }
            })
            .collect();

        let page_title = format!("practice-language — {}", language.native_name());
        Self {
            page_title,
            selected_language_bcp47: language.bcp47_code(),
            is_pt: language == Language::PortuguesePt,
            is_es: language == Language::SpanishEs,
            categories,
            tense_rows,
            total_matching,
        }
    }
}
