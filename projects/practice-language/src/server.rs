use std::sync::{Arc, Mutex};

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::task;
use tower_http::compression::CompressionLayer;

use crate::assets;
use crate::config::AppConfig;
use crate::db::Database;
use crate::domain::{
    CategoryCell, CategorySelection, CefrLevel, DomainError, Infinitive, Language, PersonNumber,
    QuestionId, QuestionMode, Seed, SessionLength, TenseMood, VerbCategory,
};
use crate::prng;
use crate::quiz::{
    self, GradedAnswer, QuestionRecord, QuizError, QuizOptions, SessionSummary, SubmittedAnswer,
};
use crate::views::{ConfiguratorTemplate, LandingTemplate};

/// Shared application state for the monolith Axum HTTP server.
#[derive(Clone)]
pub struct AppState {
    db: Arc<Mutex<Database>>,
    config: Arc<AppConfig>,
}

impl AppState {
    pub fn new(db: Database, config: AppConfig) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            config: Arc::new(config),
        }
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Returns the cumulative SQLite row-modification count on the underlying
    /// connection (used in tests to verify zero database writes for
    /// unauthenticated quiz sessions).
    #[cfg(test)]
    pub fn db_total_changes(&self) -> u64 {
        self.db
            .lock()
            .expect("database mutex poisoned")
            .total_changes()
    }

    async fn with_db<T, F>(&self, op: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&Database) -> Result<T, ApiError> + Send + 'static,
    {
        let db = Arc::clone(&self.db);
        task::spawn_blocking(move || {
            let guard = db
                .lock()
                .map_err(|_| ApiError::internal("database lock poisoned"))?;
            op(&guard)
        })
        .await
        .map_err(|e| ApiError::internal(format!("database task failed: {e}")))?
    }
}

/// Builds the full HTTP router with gzip compression enabled, zero cookies,
/// and strictly read-only unauthenticated quiz lifecycle routes.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(landing_page))
        .route("/conjugations", get(portuguese_page))
        .route("/conjugations/pt-pt", get(portuguese_page))
        .route("/conjugations/es-es", get(spanish_page))
        .route("/pt-pt", get(portuguese_page))
        .route("/es-es", get(spanish_page))
        .route("/healthz", get(healthz))
        .route("/assets/{*path}", get(serve_asset))
        .route("/api/languages/{slug}", get(language_metadata))
        .route("/api/quizzes", post(create_quiz))
        .route("/api/quizzes/check", post(check_answer))
        .route("/api/quizzes/grade", post(grade_quiz))
        .layer(CompressionLayer::new().gzip(true))
        .with_state(state)
}

#[derive(Debug, Serialize)]
struct ApiErrorBody {
    code: &'static str,
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    available: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    requested: Option<usize>,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    body: ApiErrorBody,
}

impl ApiError {
    fn not_found(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            body: ApiErrorBody {
                code,
                error: msg.into(),
                available: None,
                requested: None,
            },
        }
    }

    fn unprocessable(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            body: ApiErrorBody {
                code,
                error: msg.into(),
                available: None,
                requested: None,
            },
        }
    }

    fn internal(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            body: ApiErrorBody {
                code: "internal_error",
                error: msg.into(),
                available: None,
                requested: None,
            },
        }
    }

    fn from_domain(err: DomainError) -> Self {
        Self::unprocessable("invalid_options", err.to_string())
    }

    fn from_quiz(err: QuizError) -> Self {
        match err {
            QuizError::InsufficientQuestions {
                available,
                requested,
            } => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                body: ApiErrorBody {
                    code: "insufficient_questions",
                    error: format!(
                        "not enough matching questions to start quiz: found {available}, requested {requested}"
                    ),
                    available: Some(available),
                    requested: Some(requested),
                },
            },
            QuizError::LanguageCategoryMismatch { .. } => {
                Self::unprocessable("language_category_mismatch", err.to_string())
            },
            QuizError::AnswerCountMismatch { .. } => {
                Self::unprocessable("answer_count_mismatch", err.to_string())
            },
            QuizError::QuestionSequenceMismatch { .. } => {
                Self::unprocessable("question_sequence_mismatch", err.to_string())
            },
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}

async fn landing_page() -> Result<Html<String>, ApiError> {
    let html = LandingTemplate
        .render()
        .map_err(|e| ApiError::internal(format!("failed to render landing template: {e}")))?;
    Ok(Html(html))
}

async fn portuguese_page(State(state): State<AppState>) -> Result<Html<String>, ApiError> {
    render_configurator_page(&state, Language::PortuguesePt).await
}

async fn spanish_page(State(state): State<AppState>) -> Result<Html<String>, ApiError> {
    render_configurator_page(&state, Language::SpanishEs).await
}

async fn render_configurator_page(
    state: &AppState,
    language: Language,
) -> Result<Html<String>, ApiError> {
    let availability = state
        .with_db(move |db| {
            db.count_matrix_availability(language, QuestionMode::WithoutContext, CefrLevel::A1)
                .map_err(|e| ApiError::internal(format!("failed to query availability: {e}")))
        })
        .await?;
    let template = ConfiguratorTemplate::build(language, &availability);
    let html = template
        .render()
        .map_err(|e| ApiError::internal(format!("failed to render template: {e}")))?;
    Ok(Html(html))
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    verbs: usize,
    conjugations: usize,
    without_context_questions: usize,
    with_context_questions: usize,
}

async fn healthz(State(state): State<AppState>) -> Result<Json<HealthResponse>, ApiError> {
    let counts = state
        .with_db(|db| {
            db.reference_counts()
                .map_err(|e| ApiError::internal(format!("database health check failed: {e}")))
        })
        .await?;

    Ok(Json(HealthResponse {
        status: "ok",
        verbs: counts.verbs,
        conjugations: counts.conjugations,
        without_context_questions: counts.without_context_questions,
        with_context_questions: counts.with_context_questions,
    }))
}

async fn serve_asset(Path(path): Path<String>, headers: HeaderMap) -> Response {
    let Some(asset) = assets::lookup_asset(path.trim_start_matches('/')) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let etag_value = HeaderValue::from_str(asset.etag)
        .expect("hex-encoded SHA-256 ETag is always a valid HTTP header value");
    let cache_control = HeaderValue::from_static("no-cache");

    if let Some(inm) = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        && assets::if_none_match_matches(inm, asset.etag)
    {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag_value),
                (header::CACHE_CONTROL, cache_control),
            ],
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static(asset.content_type),
            ),
            (header::ETAG, etag_value),
            (header::CACHE_CONTROL, cache_control),
        ],
        asset.bytes,
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct LanguageMetadataQuery {
    #[serde(default = "default_mode")]
    mode: QuestionMode,
    #[serde(default = "default_cefr_max")]
    cefr_max: CefrLevel,
}

const fn default_mode() -> QuestionMode {
    QuestionMode::WithoutContext
}

const fn default_cefr_max() -> CefrLevel {
    CefrLevel::A1
}

#[derive(Debug, Serialize)]
struct TenseRowMetadata {
    tense: TenseMood,
    native_name: &'static str,
    counts: Vec<CategoryCount>,
}

#[derive(Debug, Serialize)]
struct CategoryCount {
    category: VerbCategory,
    label: &'static str,
    available: usize,
}

#[derive(Debug, Serialize)]
struct LanguageMetadataResponse {
    language: Language,
    slug: &'static str,
    bcp47: &'static str,
    native_name: &'static str,
    mode: QuestionMode,
    cefr_max: CefrLevel,
    accent_characters: &'static [char],
    session_lengths: &'static [SessionLength],
    tenses: Vec<TenseRowMetadata>,
}

async fn language_metadata(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<LanguageMetadataQuery>,
) -> Result<Json<LanguageMetadataResponse>, ApiError> {
    let language = Language::from_slug(&slug).map_err(|_| {
        ApiError::not_found("unknown_language", format!("unknown language: {slug}"))
    })?;

    let availability = state
        .with_db(move |db| {
            db.count_matrix_availability(language, query.mode, query.cefr_max)
                .map_err(|e| ApiError::internal(format!("failed to query availability: {e}")))
        })
        .await?;

    let tenses = language
        .tenses()
        .iter()
        .map(|&tense| {
            let counts = VerbCategory::ALL
                .iter()
                .map(|&category| CategoryCount {
                    category,
                    label: category.label(),
                    available: availability.get(&(tense, category)).copied().unwrap_or(0),
                })
                .collect();
            TenseRowMetadata {
                tense,
                native_name: tense.native_name(),
                counts,
            }
        })
        .collect();

    Ok(Json(LanguageMetadataResponse {
        language,
        slug: language.slug(),
        bcp47: language.bcp47_code(),
        native_name: language.native_name(),
        mode: query.mode,
        cefr_max: query.cefr_max,
        accent_characters: language.accent_characters(),
        session_lengths: &SessionLength::ALL,
        tenses,
    }))
}

#[derive(Debug, Deserialize)]
pub struct CreateQuizRequest {
    pub language: Language,
    pub mode: QuestionMode,
    pub selected_categories: Vec<CategoryCell>,
    pub cefr_max: CefrLevel,
    pub length: SessionLength,
    #[serde(default)]
    pub ignore_accents: bool,
    #[serde(default)]
    pub seed: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct QuizQuestionDto {
    pub index: usize,
    pub question_id: QuestionId,
    pub infinitive: Infinitive,
    pub tense: TenseMood,
    pub tense_label: &'static str,
    pub person: PersonNumber,
    pub person_pronoun: Option<&'static str>,
    pub person_label: Option<&'static str>,
    pub category: VerbCategory,
    pub cefr_level: CefrLevel,
    pub sentence_before: Option<String>,
    pub sentence_after: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateQuizResponse {
    pub seed: Seed,
    pub language: Language,
    pub mode: QuestionMode,
    pub cefr_max: CefrLevel,
    pub length: SessionLength,
    pub ignore_accents: bool,
    pub selected_categories_mask: u64,
    pub accent_characters: &'static [char],
    pub questions: Vec<QuizQuestionDto>,
}

fn question_to_dto(index: usize, q: &QuestionRecord) -> QuizQuestionDto {
    let prompt = q.person.prompt(q.tense);
    QuizQuestionDto {
        index,
        question_id: q.id,
        infinitive: q.infinitive.clone(),
        tense: q.tense,
        tense_label: q.tense.native_name(),
        person: q.person,
        person_pronoun: prompt.map(|p| p.pronoun),
        person_label: prompt.map(|p| p.grammatical_label),
        category: q.category,
        cefr_level: q.cefr_level,
        sentence_before: q.sentence_before.clone(),
        sentence_after: q.sentence_after.clone(),
    }
}

async fn create_quiz(
    State(state): State<AppState>,
    Json(req): Json<CreateQuizRequest>,
) -> Result<Json<CreateQuizResponse>, ApiError> {
    let categories = CategorySelection::new(req.language, &req.selected_categories)
        .map_err(ApiError::from_domain)?;

    let seed = match req.seed.as_deref().and_then(Seed::parse_optional) {
        Some(parsed) => parsed,
        None => prng::generate_random_seed()
            .map_err(|e| ApiError::internal(format!("failed to generate random seed: {e}")))?,
    };

    let options = QuizOptions::new(
        req.language,
        req.mode,
        categories,
        req.cefr_max,
        req.length,
        req.ignore_accents,
        seed,
    )
    .map_err(ApiError::from_quiz)?;

    let pool = state
        .with_db(move |db| {
            db.load_active_questions(req.language, req.mode, req.cefr_max)
                .map_err(|e| ApiError::internal(format!("failed to load questions: {e}")))
        })
        .await?;

    let generated = quiz::generate_quiz(&pool, &options).map_err(ApiError::from_quiz)?;
    let questions = generated
        .questions
        .iter()
        .enumerate()
        .map(|(idx, q)| question_to_dto(idx, q))
        .collect();

    Ok(Json(CreateQuizResponse {
        seed: options.seed(),
        language: options.language(),
        mode: options.mode(),
        cefr_max: options.cefr_max(),
        length: options.length(),
        ignore_accents: options.ignore_accents(),
        selected_categories_mask: options.categories().mask(),
        accent_characters: options.language().accent_characters(),
        questions,
    }))
}

#[derive(Debug, Deserialize)]
pub struct CheckAnswerRequest {
    pub question_id: QuestionId,
    pub answer: String,
    #[serde(default)]
    pub ignore_accents: bool,
}

async fn check_answer(
    State(state): State<AppState>,
    Json(req): Json<CheckAnswerRequest>,
) -> Result<Json<GradedAnswer>, ApiError> {
    let question_id = req.question_id;
    let question = state
        .with_db(move |db| {
            db.load_active_question_by_id(question_id)
                .map_err(|e| ApiError::internal(format!("failed to look up question: {e}")))
        })
        .await?
        .ok_or_else(|| {
            ApiError::not_found(
                "question_not_found",
                format!("active question {} not found", question_id.get()),
            )
        })?;

    Ok(Json(quiz::grade_single_question(
        &question,
        &req.answer,
        req.ignore_accents,
    )))
}

#[derive(Debug, Deserialize)]
pub struct GradeQuizRequest {
    pub language: Language,
    pub mode: QuestionMode,
    pub selected_categories: Vec<CategoryCell>,
    pub cefr_max: CefrLevel,
    pub length: SessionLength,
    #[serde(default)]
    pub ignore_accents: bool,
    pub seed: Seed,
    pub answers: Vec<SubmittedAnswer>,
}

async fn grade_quiz(
    State(state): State<AppState>,
    Json(req): Json<GradeQuizRequest>,
) -> Result<Json<SessionSummary>, ApiError> {
    let categories = CategorySelection::new(req.language, &req.selected_categories)
        .map_err(ApiError::from_domain)?;

    let options = QuizOptions::new(
        req.language,
        req.mode,
        categories,
        req.cefr_max,
        req.length,
        req.ignore_accents,
        req.seed,
    )
    .map_err(ApiError::from_quiz)?;

    let pool = state
        .with_db(move |db| {
            db.load_active_questions(req.language, req.mode, req.cefr_max)
                .map_err(|e| ApiError::internal(format!("failed to load questions: {e}")))
        })
        .await?;

    let generated = quiz::generate_quiz(&pool, &options).map_err(ApiError::from_quiz)?;
    let summary = quiz::grade_session(&generated, &req.answers).map_err(ApiError::from_quiz)?;

    Ok(Json(summary))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;
    use crate::dataset;

    fn seeded_app() -> (Router, AppState) {
        let mut db = Database::open_in_memory().unwrap();
        let verbs = dataset::build_ground_truth();
        db.seed_ground_truth(&verbs).unwrap();
        let state = AppState::new(db, AppConfig::default());
        let app = router(state.clone());
        (app, state)
    }

    async fn json_body(response: Response) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn healthz_and_embedded_static_assets_with_etag_work_without_cookies() {
        let (app, state) = seeded_app();
        let initial_changes = state.db_total_changes();

        let health = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/healthz")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
        assert!(health.headers().get(header::SET_COOKIE).is_none());
        let health_json = json_body(health).await;
        assert_eq!(health_json["status"], "ok");
        assert!(health_json["verbs"].as_u64().unwrap() > 300);
        assert!(health_json["without_context_questions"].as_u64().unwrap() > 9000);

        let asset_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/assets/style.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(asset_res.status(), StatusCode::OK);
        assert!(asset_res.headers().get(header::SET_COOKIE).is_none());
        assert_eq!(
            asset_res.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-cache"
        );
        let etag = asset_res
            .headers()
            .get(header::ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();

        let not_modified = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/assets/style.css")
                    .header(header::IF_NONE_MATCH, &etag)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(not_modified.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(not_modified.headers().get(header::ETAG).unwrap(), &etag);

        let missing = app
            .oneshot(
                Request::builder()
                    .uri("/assets/nonexistent.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);

        assert_eq!(state.db_total_changes(), initial_changes);
    }

    #[tokio::test]
    async fn full_quiz_lifecycle_is_deterministic_cookie_free_and_write_free() {
        let (app, state) = seeded_app();
        let initial_changes = state.db_total_changes();

        // 1. Query language metadata.
        let meta_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/languages/pt-pt?mode=without_context&cefr_max=A1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(meta_res.status(), StatusCode::OK);
        let meta = json_body(meta_res).await;
        assert_eq!(meta["bcp47"], "pt-PT");
        assert_eq!(meta["tenses"].as_array().unwrap().len(), 5);

        // 2. Create two quizzes with the same options and same string seed -> identical sequence.
        let create_payload = json!({
            "language": "portuguese-pt",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "pt_presente_indicativo", "category": "regular_ar" },
                { "tense": "pt_preterito_perfeito_simples", "category": "recurring_irregular" }
            ],
            "cefr_max": "A1",
            "length": 20,
            "ignore_accents": false,
            "seed": "lisboa-2026"
        });

        let create1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(create_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create1.status(), StatusCode::OK);
        assert!(create1.headers().get(header::SET_COOKIE).is_none());
        let quiz1 = json_body(create1).await;

        let create2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(create_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create2.status(), StatusCode::OK);
        let quiz2 = json_body(create2).await;

        assert_eq!(quiz1["seed"], quiz2["seed"]);
        assert!(quiz1["seed"].is_string());
        assert_eq!(quiz1["questions"], quiz2["questions"]);
        let questions = quiz1["questions"].as_array().unwrap();
        assert_eq!(questions.len(), 20);
        // Expected answer must not leak in the creation response.
        assert!(questions[0].get("expected_answer").is_none());

        // 3. Check one answer immediately via /api/quizzes/check, and gather expected answers for grading.
        let mut submitted_answers = Vec::new();
        for (idx, q) in questions.iter().enumerate() {
            let qid = q["question_id"].as_i64().unwrap();
            let check_req = json!({
                "question_id": qid,
                "answer": "wrong-answer",
                "ignore_accents": false
            });
            let check_res = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/quizzes/check")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(check_req.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(check_res.status(), StatusCode::OK);
            assert!(check_res.headers().get(header::SET_COOKIE).is_none());
            let checked = json_body(check_res).await;
            assert_eq!(checked["outcome"], "incorrect");

            // Submit the canonical expected answer for the first 14 questions and a wrong answer for the rest.
            let answer_to_submit = if idx < 14 {
                checked["expected_answer"].as_str().unwrap().to_owned()
            } else {
                "incorrecto".to_owned()
            };
            submitted_answers.push(json!({
                "question_id": qid,
                "answer": answer_to_submit
            }));
        }

        // 4. Submit completed quiz for final grading summary.
        let grade_payload = json!({
            "language": "portuguese-pt",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "pt_presente_indicativo", "category": "regular_ar" },
                { "tense": "pt_preterito_perfeito_simples", "category": "recurring_irregular" }
            ],
            "cefr_max": "A1",
            "length": 20,
            "ignore_accents": false,
            "seed": quiz1["seed"],
            "answers": submitted_answers
        });
        let grade_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes/grade")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(grade_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(grade_res.status(), StatusCode::OK);
        assert!(grade_res.headers().get(header::SET_COOKIE).is_none());
        let summary = json_body(grade_res).await;
        assert_eq!(summary["total"], 20);
        assert_eq!(summary["correct"], 14);
        assert_eq!(summary["incorrect"], 6);
        assert_eq!(summary["results"].as_array().unwrap().len(), 20);

        // Zero database writes occurred during the entire unauthenticated quiz lifecycle.
        assert_eq!(state.db_total_changes(), initial_changes);
    }

    #[tokio::test]
    async fn empty_seed_generates_random_seed_and_insufficient_pool_refuses_with_422() {
        let (app, _state) = seeded_app();

        // Empty seed string causes the backend to generate a random u64 seed.
        let empty_seed_payload = json!({
            "language": "spanish-es",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "es_presente_indicativo", "category": "regular_ar" }
            ],
            "cefr_max": "A1",
            "length": 20,
            "ignore_accents": true,
            "seed": "   "
        });
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(empty_seed_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = json_body(res).await;
        let seed_str = body["seed"]
            .as_str()
            .expect("seed must be serialized as a decimal string");
        assert!(seed_str.parse::<u64>().is_ok());
        assert_eq!(body["questions"].as_array().unwrap().len(), 20);

        // Seeds above JS Number.MAX_SAFE_INTEGER (2^53 - 1) round-trip as exact
        // decimal strings between /api/quizzes and /api/quizzes/grade.
        let large_seed_payload = json!({
            "language": "spanish-es",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "es_presente_indicativo", "category": "regular_ar" }
            ],
            "cefr_max": "A1",
            "length": 20,
            "ignore_accents": false,
            "seed": "9007199254740993"
        });
        let large_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(large_seed_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(large_res.status(), StatusCode::OK);
        let large_quiz = json_body(large_res).await;
        assert_eq!(large_quiz["seed"], "9007199254740993");
        let large_answers: Vec<Value> = large_quiz["questions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| json!({ "question_id": q["question_id"], "answer": "x" }))
            .collect();
        let large_grade_payload = json!({
            "language": "spanish-es",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "es_presente_indicativo", "category": "regular_ar" }
            ],
            "cefr_max": "A1",
            "length": 20,
            "ignore_accents": false,
            "seed": large_quiz["seed"],
            "answers": large_answers
        });
        let large_grade_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes/grade")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(large_grade_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(large_grade_res.status(), StatusCode::OK);
        let large_summary = json_body(large_grade_res).await;
        assert_eq!(large_summary["seed"], "9007199254740993");
        assert_eq!(large_summary["total"], 20);

        // Requesting 100 with-context questions when none are imported must refuse with 422.
        let insufficient_payload = json!({
            "language": "spanish-es",
            "mode": "with_context",
            "selected_categories": [
                { "tense": "es_presente_indicativo", "category": "regular_ar" }
            ],
            "cefr_max": "A1",
            "length": 100,
            "ignore_accents": false
        });
        let refuse = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(insufficient_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(refuse.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let err_body = json_body(refuse).await;
        assert_eq!(err_body["code"], "insufficient_questions");
        assert_eq!(err_body["available"], 0);
        assert_eq!(err_body["requested"], 100);

        // Cross-language tense in selected_categories is rejected with 422.
        let mismatch_payload = json!({
            "language": "spanish-es",
            "mode": "without_context",
            "selected_categories": [
                { "tense": "pt_presente_indicativo", "category": "regular_ar" }
            ],
            "cefr_max": "A1",
            "length": 20
        });
        let mismatch = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/quizzes")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(mismatch_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(mismatch.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let mismatch_body = json_body(mismatch).await;
        assert_eq!(mismatch_body["code"], "invalid_options");
    }

    #[tokio::test]
    async fn ssr_configurator_pages_render_native_matrices_with_zero_cookies_and_zero_third_party_urls()
     {
        let (app, state) = seeded_app();
        let initial_changes = state.db_total_changes();

        // Verify landing page `/` lists Conjugations in an ordered list with a plain text title.
        let landing_res = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(landing_res.status(), StatusCode::OK);
        assert!(landing_res.headers().get(header::SET_COOKIE).is_none());
        assert_eq!(
            landing_res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        let landing_html = String::from_utf8(
            landing_res
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert_eq!(landing_html.matches("<h1>").count(), 1);
        assert!(landing_html.contains("<h1>practice-language</h1>"));
        assert!(!landing_html.contains("<a href=\"/\">practice-language</a>"));
        assert!(landing_html.contains("<ul class=\"exercise-list\">"));
        assert!(landing_html.contains("<a href=\"/conjugations\">Conjugations</a>"));
        assert!(landing_html.contains("Focused verb conjugation practice via keyboard typing."));
        assert!(!landing_html.contains("http://"));
        assert!(!landing_html.contains("https://"));

        for (uri, expected_tense, forbidden_tense, expected_bcp47) in [
            (
                "/conjugations",
                "Presente do indicativo",
                "Estar + gerundio",
                "pt-PT",
            ),
            (
                "/conjugations/pt-pt",
                "Pretérito perfeito simples",
                "Pretérito indefinido",
                "pt-PT",
            ),
            (
                "/conjugations/es-es",
                "Estar + gerundio",
                "Presente do indicativo",
                "es-ES",
            ),
            (
                "/pt-pt",
                "Pretérito perfeito simples",
                "Pretérito indefinido",
                "pt-PT",
            ),
            (
                "/es-es",
                "Estar + gerundio",
                "Presente do indicativo",
                "es-ES",
            ),
        ] {
            let res = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK, "GET {uri}");
            assert!(res.headers().get(header::SET_COOKIE).is_none());
            assert_eq!(
                res.headers().get(header::CONTENT_TYPE).unwrap(),
                "text/html; charset=utf-8"
            );

            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            let html = String::from_utf8(bytes.to_vec()).unwrap();

            assert_eq!(html.matches("<h1").count(), 1, "exactly one <h1> on {uri}");
            assert!(html.contains(
                "<h1 id=\"page-breadcrumb\"><a href=\"/\">practice-language</a> &gt; Conjugations</h1>"
            ));
            assert!(html.contains(
                "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
            ));
            assert!(html.contains("href=\"/assets/style.css\""));
            assert!(html.contains("src=\"/assets/app.js\""));
            assert!(!html.contains("http://"), "no third-party http:// on {uri}");
            assert!(
                !html.contains("https://"),
                "no third-party https:// on {uri}"
            );
            assert!(!html.contains("<svg"), "no SVG UI icons on {uri}");
            assert!(
                html.contains(expected_tense),
                "expected {expected_tense} on {uri}"
            );
            assert!(
                !html.contains(forbidden_tense),
                "unexpected {forbidden_tense} on {uri}"
            );
            assert!(html.contains(&format!("lang=\"{expected_bcp47}\"")));
            assert!(html.contains("🇵🇹 português"));
            assert!(html.contains("🇪🇸 español"));
            assert!(html.contains("id=\"mode-description\""));
            assert!(html.contains("<legend>6. Advanced options</legend>"));
            assert!(!html.contains("<nav class=\"lang-nav\""));
            assert!(!html.contains("<details"));
            assert!(!html.contains("<footer"));
            assert!(!html.contains("id=\"quiz-quit-btn\""));
            assert!(!html.contains("Focused verb conjugation practice via keyboard typing."));
            assert!(html.contains("id=\"quiz-feedback-detail\" class=\"feedback-detail\" hidden"));
            assert!(html.contains("id=\"cefr-a1\""));
            assert!(html.contains("id=\"cefr-a2\""));
            assert!(html.contains("id=\"view-quiz\""));
            assert!(html.contains("id=\"view-summary\""));
            assert!(html.contains("id=\"accent-keypad\""));
        }

        // Verify app.js asset serving and privacy/styling invariants on CSS and JS.
        let js_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/assets/app.js")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(js_res.status(), StatusCode::OK);
        assert!(js_res.headers().get(header::SET_COOKIE).is_none());
        assert_eq!(
            js_res.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-cache"
        );
        let js_etag = js_res
            .headers()
            .get(header::ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let js_body = String::from_utf8(
            js_res
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(!js_body.contains("document.cookie"));
        assert!(!js_body.contains("localStorage"));
        assert!(!js_body.contains("sessionStorage"));
        assert!(!js_body.contains("innerHTML"));

        let js_304 = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/assets/app.js")
                    .header(header::IF_NONE_MATCH, &js_etag)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(js_304.status(), StatusCode::NOT_MODIFIED);

        let css_res = app
            .oneshot(
                Request::builder()
                    .uri("/assets/style.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let css_body = String::from_utf8(
            css_res
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(css_body.contains("#ffffee"));
        assert!(css_body.contains("#000000"));
        assert!(css_body.contains("#0000ee"));
        assert!(css_body.contains("a:visited"));
        assert!(css_body.contains("button.link"));
        assert!(css_body.contains("text-shadow"));
        assert!(css_body.contains("44px"));
        assert!(!css_body.contains("transition:"));
        assert!(!css_body.contains("animation:"));

        assert_eq!(state.db_total_changes(), initial_changes);
    }

    #[test]
    fn vanilla_js_behavior_suite_passes() {
        use std::path::Path;
        use std::process::Command;

        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let app_js = manifest_dir.join("assets/app.js");
        let test_js = manifest_dir.join("assets/app_test.js");

        let output = Command::new("qjs")
            .arg("-I")
            .arg(&app_js)
            .arg(&test_js)
            .output()
            .expect("failed to invoke `qjs` (QuickJS is provided by `nix develop`)");
        assert!(
            output.status.success(),
            "JS behavior tests failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}
