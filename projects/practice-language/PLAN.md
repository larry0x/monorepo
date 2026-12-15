# Implementation Plan

This is a living document tracking the implementation roadmap, per-phase acceptance criteria, progress, and deferred features for `practice-language`. For the product and technical specification, see [README.md](./README.md).

## Branching Workflow

- Every phase is implemented as one PR (Pull Request) targeting the epic branch `epic/practice-language`.
- `epic/practice-language` merges into `main` only after Part I (Phases 0 through 4) is complete and delivers a minimally working self-hostable instance.
- Update this file in each phase's PR to record completed phases, dataset attributions added, and any adjusted acceptance criteria.

## Part I: Minimal Self-Hostable Instance

### Phase 0 — Toolchain, Workspace Wiring, Specification, and Plan (`PR 0`)

- **Status:** Done (merged into `epic/practice-language` via PR #21)
- **Deliverables:**
  - Add `projects/practice-language` as a binary crate member of the root Cargo workspace (`edition = "2024"`, `license = "Apache-2.0"`, minimal `src/main.rs` stub).
  - Author `projects/practice-language/README.md`, `projects/practice-language/PLAN.md`, and `projects/practice-language/NOTICE`.
  - Ensure CI (Continuous Integration) runs on pull requests targeting `epic/*` branches as well as `main`.
- **Acceptance criteria:**
  - `just ci` passes with zero warnings across Nix, Rust, TOML (Tom's Obvious Minimal Language), YAML (YAML Ain't Markup Language), Markdown, and Biome checks.
  - `cargo build -p practice-language` succeeds.
  - `README.md` and `PLAN.md` document all agreed linguistic, dataset, schema, visual, legal, SEO (Search Engine Optimization), and roadmap decisions with zero unresolved placeholders.

### Phase 1 — Ground-Truth Dataset Pipeline and Database Core (`PR 1`)

- **Status:** Done (PR #22)
- **Deliverables:**
  - Clean-room Apache-2.0 morphological conjugator and curated CEFR (Common European Framework of Reference for Languages) A1–A2 verb inventories anchored on _Referencial Camões PLE (Português Língua Estrangeira)_ and _PCIC (Plan Curricular del Instituto Cervantes)_ (verified offline against Paralex _VeLePor_ 2.0.2 / _VeLeSpa_, which are phonemic-only without `orth_form`, and against UniMorph `por` / `spa`), composing Spanish multi-word tenses (_estar + gerundio_, _pretérito perfecto compuesto_), including reflexive verbs, excluding _vós_, _vosotros_ / _vosotras_, 1st-person plural imperative, and Portuguese mesoclisis, running the deterministic slot-level regularity classifier, and supporting JSON export (`export-dataset`) and SQLite seeding (`seed-db`).
  - No upstream dataset files are redistributed in the repository in Phase 1, so `NOTICE` requires no third-party entries yet.
  - SQLite database module (`rusqlite` with `bundled`, WAL (Write-Ahead Logging) mode, `STRICT` tables, `PRAGMA foreign_keys = ON`, `sea-query` numbered migrations): `verbs`, `conjugations`, and `questions` (deterministic without-context questions), plus idempotent startup seeding.
  - Pure-function domain types (validating newtypes) and answer grader (whitespace trimming, whitespace normalization, case folding, strict versus accent-ignored comparison).
- **Acceptance criteria:**
  - Specification-derived unit tests verify slot-level classification (including _pagar_ -> _paguei_ as recurring irregular and _pagaste_ / _pagou_ as regular _-ar_, Spanish multi-word tenses classified by the target verb, reflexive verbs requiring pronouns, absence of _vós_, _vosotros_, 1st-person plural imperative, and mesoclisis), strict versus accent-ignored grading (_falámos_ versus _falamos_), and idempotent migrations.
  - Seeded database passes `PRAGMA foreign_key_check` with zero errors.
  - `just ci` passes.

### Phase 2 — With-Context Question Pipeline, Offline Dataset Builder, and XDG Paths (`PR 2`)

- **Status:** Done (PR #23)
- **Deliverables:**
  - Four-stage automated verification pipeline (`src/context.rs`, `src/context/vocab.rs`) for A1–A2 European Portuguese and European Spanish fill-in-the-blank sentences (ground-truth check with European Portuguese proclisis `answer_override` and mesoclisis rejection, regional dialect filter, CEFR vocabulary ceiling check, and temporal/person cue unambiguity check).
  - Separate offline `dataset-builder` binary (`src/bin/dataset_builder.rs`) populating ground truth (`populate-ground-truth`) and verifying/importing external with-context question files (`verify-context`, `import-context`) directly into the single SQLite database (`practice-language.sqlite3`), keeping the runtime server binary (`src/bin/practice_language.rs`) free of embedded dataset bytes and seeding logic, and keeping the production database out of Git.
  - Pure-function XDG (X Desktop Group) path resolver (`src/paths.rs`) defaulting configuration to `~/.config/practice-language/config.toml` and persistent data to `~/.local/share/practice-language/practice-language.sqlite3`.
  - SQLite Migration `0002` (partial unique index for idempotent `mode = 1` import) and `seed_context_questions` preserving manually retired `active = 0` questions and retiring omitted ones in one transaction.
  - Because no third-party datasets are redistributed in the repository, `NOTICE` requires no third-party entries.
- **Acceptance criteria:**
  - Automated verifier unit tests confirm rejection of mismatched answers, dialect violations, above-level vocabulary, mesoclisis, duplicate sentences, and ambiguous blanks.
  - End-to-end offline builder verification confirms populating a fresh SQLite database with ground truth and importing verified A1–A2 with-context questions across all active `(language, cefr_level, tense_mood, verb_category)` buckets, with `PRAGMA foreign_key_check` clean and zero dataset bytes embedded in the server binary.
  - `just ci` passes.

### Phase 3 — Deterministic Quiz Engine and HTTP Server (`PR 3`)

- **Status:** Done (PR #24)
- **Deliverables:**
  - Pure-function quiz generator using a self-contained deterministic PRNG (Pseudorandom Number Generator) (`SplitMix64` / `Xoshiro256++`): filters `questions` by Options 1 through 4 (cumulative CEFR ceiling and slot-level category selection), refuses to start with a clear error when fewer matching questions exist than the requested session length (`20`, `50`, `100`), and draws a duplicate-free sequence determined solely by `(options, seed)`.
  - Pure-function session grader computing per-question results and summary scores.
  - Monolith `axum` HTTP (Hypertext Transfer Protocol) server (`clap` + TOML configuration), `/healthz`, embedded static assets (`ETag`, `Cache-Control: no-cache`), and quiz lifecycle routes requiring zero cookies and zero database writes for unauthenticated sessions.
- **Acceptance criteria:**
  - Pure-function unit tests verify seed determinism, random seed generation when empty, insufficient-question refusal, cumulative CEFR filtering, and slot-level category filtering.
  - HTTP integration tests exercise quiz creation, answer submission, refusal errors, and final grade summaries.
  - `just ci` passes.

### Phase 4 — Minimal Text-Only UI, Blue Shadowed Links, Quiz UX, and Mobile Responsiveness (`PR 4`)

- **Status:** Done (PR #25)
- **Deliverables:**
  - `askama` HTML (Hypertext Markup Language) templates and embedded CSS (Cascading Style Sheets) implementing Section 4 of [README.md](./README.md) (cream `#ffffee` background, `#000000` monospace text, blue links and `button.link` controls without underlines and with subtle hover shadow, visited links remaining blue, zero animations).
  - Landing page (`/`) listing exercises and configurator screens (`/conjugations`, `/conjugations/pt-pt`, `/conjugations/es-es`) with breadcrumb headers, dynamic language-specific conjugation matrix tables, cumulative CEFR checkbox locking (`A2` auto-checks and disables `A1`), session length presets (`20`, `50`, `100`), and an "Advanced options" box holding ignore accents and random seed.
  - Duolingo-style quiz UX (User Experience): top progress indicator, centered question (pronoun and grammatical label in without-context mode; blanked sentence and infinitive in with-context mode), bottom keyboard text input with language-specific accented-character buttons preserving mobile focus, per-question feedback, and final review table.
  - Responsive phone and tablet layout with touch targets of at least 44 by 44 pixels.
- **Acceptance criteria:**
  - **Self-hosting milestone reached:** Running the compiled binary locally or on a server allows a user on desktop, phone, or tablet to configure and complete a Portuguese or Spanish quiz and review grades with zero third-party requests and zero cookies.
  - Automated DOM (Document Object Model) / JS (JavaScript) checks verify cumulative CEFR locking, accent-button insertion, and quiz progression; CSS and JS pass Biome checks.
  - `just ci` passes.

## Part II: Full Public Release Features

### Phase 5 — Anonymous Usage Statistics (`PR 5`)

- **Status:** Pending
- **Deliverables:**
  - Database migration adding `question_stats` and `global_stats`.
  - Option 9 ("Share anonymous usage data", defaulted to checked) inside the "Advanced options" box.
  - Single-transaction aggregate increments on completed sessions when Option 9 is checked, persisting zero IP (Internet Protocol) addresses, user agents, cookies, or per-answer timestamps.
  - Public `/stats` page (and highlights on `/`) displaying total sessions completed and total conjugations answered (correctly and incorrectly), broken down by language, tense-mood, and verb category (with no unique-user counter).
- **Acceptance criteria:**
  - Integration tests confirm increments occur when Option 9 is checked and zero writes occur when unchecked.
  - Unauthenticated quiz execution sets zero cookies and zero browser storage entries.
  - `just ci` passes.

### Phase 6 — Optional Passwordless Email Accounts, Data Export, and Account Deletion (`PR 6`)

- **Status:** Pending
- **Deliverables:**
  - Database migration adding `users`, `login_tokens`, `auth_sessions`, `user_sessions` (including 8-byte `selected_categories_mask`), and `user_answers` (`WITHOUT ROWID`, no raw typed strings).
  - Reliable SMTP (Simple Mail Transfer Protocol) magic-link delivery via `lettre` (`rustls` + `webpki-roots` with database outbox retries) and in-memory-only rate limiting.
  - Completed-session persistence for logged-in users independent of Option 9 (partial abandoned sessions are not persisted).
  - `/account` controls for sign out, **Download my data (JSON)** (JavaScript Object Notation) (GDPR (General Data Protection Regulation) Article 20), and **Delete account** (`ON DELETE CASCADE`, enabling immediate re-registration with the identical email address).
- **Acceptance criteria:**
  - End-to-end tests (using an in-memory SMTP test sink) verify magic-link login, expiry, single-use consumption, session logging, Option 9 independence, JSON export completeness, and account deletion followed by immediate re-registration with the identical email address.
  - Security tests verify `HttpOnly`/`Secure`/`SameSite=Lax` cookies, CSRF (Cross-Site Request Forgery) enforcement, and zero secrets, emails, or IP addresses in logs.
  - `just ci` passes.

### Phase 7 — Personal Analytics and Targeted Practice (`PR 7`)

- **Status:** Pending
- **Deliverables:**
  - Pure-function analytics module summarizing completed sessions (UTC (Coordinated Universal Time) timestamps and options) and per-user accuracy grouped by language, tense-mood, verb category, matrix entry, and individual verb.
  - Plain monospace analytics tables on `/account` with one-click **Practice weakest categories** links pre-populating the configurator.
- **Acceptance criteria:**
  - Pure-function unit tests verify empty history, multi-session aggregation, tie-breaking, and pre-filled configurator URLs (Uniform Resource Locators).
  - Authorization tests confirm strict per-user isolation.
  - `just ci` passes.

### Phase 8 — PWA Packaging, SEO Hardening, Legal Pages, and Credits (`PR 8`)

- **Status:** Pending
- **Deliverables:**
  - PWA (Progressive Web App) assets: `/manifest.webmanifest`, monochrome home-screen icons, and a minimal static-asset service worker.
  - SEO infrastructure: per-route metadata, `<link rel="canonical">`, Open Graph tags, `noindex, nofollow` on quiz/login/account routes, JSON-LD (JavaScript Object Notation for Linked Data) (`LearningResource` / `WebApplication`), `/robots.txt`, and dynamic `/sitemap.xml`.
  - `/privacy` (GDPR Articles 13–14 policy with configurable operator contact information) and `/credits` (dataset licenses and attributions matching `NOTICE` / ingested dataset metadata), linked from every page footer.
- **Acceptance criteria:**
  - Integration tests verify `/robots.txt`, `/sitemap.xml`, `/manifest.webmanifest`, `/privacy`, `/credits`, canonical URLs, `noindex` rules on private routes, and valid JSON-LD payloads.
  - Zero third-party requests and zero tracking cookies (confirming no cookie banner is required).
  - `just ci` passes.

## Deferred Features

The following features are intentionally outside the current roadmap and tracked here for future evaluation:

- **Multiple-choice input method (Option 6):** Deferred so initial drills prioritize active recall and spelling via keyboard typing.
- **Nix package derivation (`package.nix`):** Deferred; the application builds and runs directly via Cargo (`cargo run` / `cargo build --release`) or standard container builds (`Dockerfile`) without requiring Nix packaging.
- **CEFR B1 and B2 expansion:** Additional vocabulary and tense-moods (such as subjunctive and compound pluperfect) for European Portuguese and European Spanish.
- **Additional languages:** Italian (`it-IT`) via Paralex _LeFFI_ and _Profilo della lingua italiana_, and additional languages (such as German or Dutch) later.
- **Additional exercise categories:** Non-conjugation drills (such as translation from English or audio transcription) enabled by the broader `practice-language` scope.
- **Public per-verb conjugation reference pages:** Read-only pages (for example, `/pt-pt/verbs/falar`) generated from the ground-truth table for organic search discovery.
- **Offline-first PWA quiz execution:** Caching datasets locally in the browser for offline practice.
