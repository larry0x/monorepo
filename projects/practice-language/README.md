# practice-language

This file is the authoritative specification and implementation roadmap for `practice-language`, a web application for learning Romance language verb conjugations (and, in future extensions, additional language-practice exercises).

## 1. Objectives and Properties

`practice-language` provides focused, distraction-free verb conjugation drills on the web.

- **Web-only, responsive, installable as a PWA (Progressive Web App):** No native desktop or mobile clients. The layout adapts to phone, tablet, and desktop screens so mobile users can add the application to their home screen as a PWA.
- **Single Rust monolith binary:** One executable serves SSR (Server-Side Rendering) HTML (Hypertext Markup Language) pages, embedded CSS (Cascading Style Sheets), embedded minimal vanilla JS (JavaScript), and an embedded SQLite database (`rusqlite` with the `bundled` feature). No external database server and no Node.js runtime are required.
- **Zero third-party runtime dependencies:** Pages load nothing from external origins — no web fonts, external scripts, external stylesheets, analytics trackers, or CDNs (Content Delivery Networks).
- **Minimal text-only visual style:** Retro 1990s web layout (monospace typography, cream background, plain semantic tables, Unicode symbols instead of icon fonts or SVG (Scalable Vector Graphics) UI (User Interface) icons, zero animations, zero transitions) paired with blue shadowed links modeled after the Agda programming language wiki.
- **Reproducible quiz sessions:** Given identical quiz configuration options and an identical random seed, the server produces the identical ordered sequence of questions, _assuming_ the underlying dataset version has not changed.
- **Privacy by design:** Unauthenticated sessions set zero cookies and persist zero IP (Internet Protocol) addresses or user-agent strings. Anonymous aggregate statistics are bounded in storage size and contain zero user or session identifiers. Optional user accounts support self-service data export and full account deletion with immediate email re-registration.
- **Open-source licensing:** Application source code is licensed under Apache-2.0 (Apache License 2.0). Upstream linguistic dataset licenses and attributions are tracked separately in [NOTICE](./NOTICE) and exposed on `/credits`.

## 2. Linguistic Scope and Rules

### 2.1 Initial Languages and CEFR Levels

The initial scope covers CEFR (Common European Framework of Reference for Languages) levels **A1** and **A2** for:

- **European Portuguese (`pt-PT`)**
- **European Spanish (`es-ES`)**

The data model and codebase are designed to expand later to CEFR **B1** and **B2** and to **Italian (`it-IT`)**.

### 2.2 Orthographic Standards

- **European Portuguese:** **AO90 (Acordo Ortográfico da Língua Portuguesa de 1990)** consistently (for example, `para` without an acute accent for 3rd-person singular present of `parar`, and `atuar` rather than `actuar`). European Portuguese _pretérito perfeito simples_ 1st-person plural retains the standard acute accent (`falámos`).
- **European Spanish:** **Post-2010 RAE (Real Academia Española) orthography** (monosyllabic verb forms such as `fui`, `fue`, `dio`, `vio`, `rio`, and `guio` take no written accent mark).

### 2.3 Grammatical Person Slots

Both `vós` (European Portuguese) and `vosotros / vosotras` (European Spanish) are omitted.

**Standard tenses (5 person slots):**

| Person and number | European Portuguese (`pt-PT`) | European Spanish (`es-ES`) |
| --- | --- | --- |
| 1st-person singular | `eu` | `yo` |
| 2nd-person singular | `tu` | `tú` |
| 3rd-person singular | `ele / ela / você` | `él / ella / usted` |
| 1st-person plural | `nós` | `nosotros / nosotras` |
| 3rd-person plural | `eles / elas / vocês` | `ellos / ellas / ustedes` |

**_Imperativo afirmativo_ (3 person slots):**

1st-person singular does not exist in the imperative, and 1st-person plural (`nós` in Portuguese, `nosotros / nosotras` in Spanish) is omitted because everyday spoken usage overwhelmingly uses periphrastic `vamos + infinitivo` / `vamos a + infinitivo`.

| Person and number | European Portuguese (`pt-PT`) | European Spanish (`es-ES`) |
| --- | --- | --- |
| 2nd-person singular | `tu` | `tú` |
| 3rd-person singular (formal) | `você` | `usted` |
| 3rd-person plural (formal) | `vocês` | `ustedes` |

### 2.4 Tense-Mood Rows (Native-Language Labels)

Conjugation row names are always displayed in the target language rather than in English, and the available rows differ by language.

- **European Portuguese (`pt-PT`, A1–A2):**
  1. _Presente do indicativo_
  2. _Pretérito perfeito simples_
  3. _Pretérito imperfeito_
  4. _Imperativo afirmativo_
  5. _Futuro do indicativo_

  _Notes for European Portuguese:_ The gerund is omitted because standard European Portuguese uses `estar a + infinitivo` rather than the gerund. Periphrastic `ir + infinitivo` (`vou falar`) is omitted as a conjugation row because the target verb remains in the unchanged infinitive. With-context sentences targeting synthetic _Futuro do indicativo_ use contexts natural to European Portuguese (such as epistemic supposition or formal announcements).

- **European Spanish (`es-ES`, A1–A2):**
  1. _Presente de indicativo_
  2. _Estar + gerundio_ (the user types both the conjugated form of `estar` and the gerund of the target verb, for example, `estoy hablando` or `estás durmiendo`)
  3. _Pretérito perfecto compuesto_ (the user types both the conjugated form of `haber` and the past participle, for example, `he hablado` or `has escrito`)
  4. _Pretérito indefinido_
  5. _Pretérito imperfecto_
  6. _Futuro simple_
  7. _Imperativo afirmativo_

### 2.5 Verb Regularity Categories (Slot-Level Classification)

The conjugation configurator displays a table whose rows are tense-moods and whose columns are five verb categories:

1. Regular `-ar` verbs
2. Regular `-er` verbs
3. Regular `-ir` verbs
4. Recurring irregular verbs (orthographic or stem-changing rules shared across multiple verbs, such as Portuguese `-gar -> -guei` in `pagar -> paguei` and `chegar -> cheguei`, or Spanish `e -> ie`, `o -> ue`, `e -> i`, `-gar/-car/-zar`, `-cer -> -zco`)
5. Non-recurring irregular verbs (idiosyncratic conjugations unique to an individual verb, such as `ser`, `ir`, `ter`, `estar`, `pôr`, `fazer`)

Classification is evaluated at the **individual conjugation-slot level** `(verb, tense_mood, person_number)`:

- Example: for European Portuguese `pagar` in _Pretérito perfeito simples_, `(pagar, pretérito perfeito simples, 1st-person singular)` (`paguei`) is classified as **recurring irregular**, whereas `pagaste`, `pagou`, `pagámos`, and `pagaram` are classified as **regular `-ar`**. If a user checks only `(Pretérito perfeito simples, Recurring irregular)` and unchecks `(Pretérito perfeito simples, Regular -ar)`, `paguei` is eligible to appear and `pagaste` / `pagou` / `pagámos` / `pagaram` are excluded.
- **Spanish multi-word tenses (`estar + gerundio` and `pretérito perfecto compuesto`):** Classified strictly by the regularity of the **target verb's gerund or past participle** (for example, `estoy hablando` is regular `-ar`, `estoy durmiendo` is recurring irregular, and `he escrito` is non-recurring irregular), never by the auxiliary verbs `estar` or `haber`.

### 2.6 Reflexive Verbs and Grammatical Exclusions

- **Reflexive / pronominal verbs are included in A1–A2:** The user must type the reflexive pronoun together with the conjugated verb (for example, `levanto-me`, `não me levanto`, `me levanto`, `levántate`).
- **Mesoclisis is excluded:** European Portuguese mesoclisis (for example, `levantar-me-ei`) is never quizzed. No without-context questions are activated for European Portuguese reflexive verbs in _Futuro do indicativo_, and the with-context sentence pipeline explicitly excludes sentences that would trigger mesoclisis.
- **European Portuguese proclisis in with-context mode:** The `conjugations` table stores the canonical standalone form (enclisis for European Portuguese reflexive verbs, such as `levanto-me`). When a European Portuguese with-context sentence contains a syntactic proclisis trigger (such as negation `não`), the corresponding row in `questions` stores `answer_override` with the proclitic form (for example, `me levanto`), and grading compares against `COALESCE(questions.answer_override, conjugations.form)`.
- **Impersonal and defective verbs:** Weather and impersonal verbs (`chover`, `llover`, `nevar`) are quizzed only in 3rd-person singular. Defective verbs exclude non-existent or archaic slots (for example, Spanish `soler` lacks future and imperative; Portuguese `abolir` and `falir` lack 1st-person singular present indicative).
- **Exclusions reserved for future B1–B2 and Italian phases:**
  - European Portuguese: exclude literary _pretérito mais-que-perfeito simples_ (`falara`; use compound `tinha falado` instead). Retain _futuro do conjuntivo_ (`quando eu falar`), which is used daily in Portugal.
  - European Spanish: exclude archaic _futuro de subjuntivo_ (`hablare`), _futuro compuesto de subjuntivo_, and literary _pretérito anterior_ (`hube hablado`).
  - Future Italian: exclude literary _trapassato remoto_ (`ebbi parlato`) and archaic third-person subject pronouns (`egli`, `ella`, `esso`, `essa`, `essi`, `esse`, replaced by `lui`, `lei`, `loro`).

## 3. User Experience and Application Flow

### 3.1 Welcome and Configurator Pages (`/`, `/pt-pt`, `/es-es`)

The configurator presents the following options before the **Start quiz** action control:

1. **Language:** European Portuguese or European Spanish. Switching languages dynamically updates the conjugation table rows, native-language labels, and accent keypad configuration.
2. **Mode:**
   - **Without context:** Displays the infinitive, the target tense-mood name in the native language, and **both** the subject pronoun and the grammatical label (for example, `eu (1.ª pessoa do singular)`).
   - **With context:** Displays the infinitive and a sentence containing a blank where the conjugated verb belongs; the user infers the required conjugation from sentence cues.
3. **Conjugation table:** Matrix of tense-mood rows by verb-category columns with an individual checkbox in every active table entry (plus convenience toggles for selecting or clearing an entire row or column).
4. **CEFR vocabulary level:** Cumulative ceiling (`A1`, `A2`, with `B1`, `B2` planned). Selecting `A2` automatically checks and disables `A1` so `A1` cannot be unchecked unless `A2` is unchecked first. Both the target verb and every non-target word in with-context sentences stay within the chosen CEFR ceiling.
5. **Session length:** Preset choices of **20**, **50**, or **100** questions. If fewer active questions match Options 1 through 4 than the requested session length, the backend refuses to start the quiz and returns a clear error message.
6. **Input method:** Keyboard typing only in the current scope (multiple-choice input is deferred; see Section 10).
7. **Advanced options (collapsed inside `<details>`):**
   - **Ignore accents:** Toggle accepting unaccented characters as equivalent to accented characters (for example, accepting `falamos` when the strict answer is `falámos`).
   - **Random seed:** Optional integer or string seed used to select the question sequence deterministically from the matching pool. Leaving the input empty causes the backend to generate a random seed.
   - **Share anonymous usage data:** Checkbox defaulted to checked (added in Phase 5).

### 3.2 Quiz Screen

- **Layout:** Top progress indicator, centered question prompt, bottom text input accompanied by language-specific accented-character buttons (for example, `á`, `à`, `â`, `ã`, `ç`, `é`, `ê`, `í`, `ó`, `ô`, `õ`, `ú` for European Portuguese; `á`, `é`, `í`, `ñ`, `ó`, `ú`, `ü` for European Spanish). Pressing an accented-character button inserts the character at the current cursor position without dismissing the mobile on-screen keyboard.
- **Grading:** Leading and trailing whitespace are trimmed, internal whitespace runs are normalized to a single space (for multi-word answers such as `estoy hablando` or `me levanto`), and comparison is case-insensitive. When **Ignore accents** is enabled, Unicode NFD (Normalization Form Canonical Decomposition) strips combining diacritical marks from both expected and submitted strings before comparison.
- **Feedback and summary:** Immediate per-question feedback showing whether the answer was correct and displaying the canonical expected answer, followed by an end-of-session grade and full question-by-question review table.

### 3.3 Optional Accounts and Personal Analytics (Phases 6 and 7)

- **Passwordless email authentication:** Users enter an email address and receive a single-use expiring login link over SMTP (Simple Mail Transfer Protocol).
- **Session history:** For authenticated users, every **completed** quiz session is persisted (abandoned or incomplete sessions are discarded). Stored data records the UTC (Coordinated Universal Time) timestamp, session configuration options, and `(question_id, is_correct)` per question (without storing raw typed input text). Personal logging operates independently of the anonymous usage data checkbox.
- **Weakness analytics:** Plain tables on `/account` summarize accuracy and error counts by language, tense-mood, verb category, matrix entry, and individual verb, with one-click links that pre-populate the configurator with the user's highest-error categories.
- **Data portability and account deletion:** `/account` provides **Download my data (JSON)** (JavaScript Object Notation) and **Delete account**. Deleting an account deletes the user record and cascades across all personal sessions, answers, and login tokens in a single transaction, immediately allowing a new account to be opened with the identical email address.

## 4. Visual Style

The application adopts a minimal, text-only 1990s web aesthetic:

- **Typography and color:** `background-color: #ffffee`, `color: #000000`, `font-family: monospace`, `font-size: 1rem` on `body` (explicit `1rem` avoids browser shrinkage of default monospace sizes), `font: inherit` on form controls.
- **Layout:** Centered `<main>` column (`max-width: 760px`), `scrollbar-gutter: stable` on `html`, plain semantic HTML tables, `1px solid #000000` borders where grouping is needed, zero animations, zero transitions, and Unicode symbols only (zero SVG UI icons or icon fonts).
- **Links (`<a>`) and action controls (`button.link`):** Styled after the Agda programming language wiki — blue text (`#0000ee`), zero underline (`text-decoration: none`), subtle blue `text-shadow` at rest, stronger `text-shadow` on `:hover` and `:focus-visible`. Visited links (`a:visited`) remain blue with the identical shadow. Buttons acting as text controls (`button.link`) share the exact same styling as `<a>`.
- **Mobile and tablet ergonomics:** Responsive `<meta name="viewport" content="width=device-width, initial-scale=1">` and interactive touch targets (checkboxes, accented-character buttons, submit controls) of at least 44 by 44 pixels on touch devices.

## 5. Datasets and Offline Build Pipelines

### 5.1 Ground-Truth Conjugation Dataset

- **Primary sources:** Academic Paralex morphological lexicons on Zenodo — _VeLePor_ (European Portuguese, CC BY 4.0 (Creative Commons Attribution 4.0 International)) and _VeLeSpa_ (Peninsular Spanish, open Zenodo license) — cross-checked against official CEFR inventories (_Referencial Camões PLE (Português Língua Estrangeira)_ and _PCIC (Plan Curricular del Instituto Cervantes)_). Future Italian support targets Paralex _LeFFI_ and _Profilo della lingua italiana_.
- **Deterministic processing:** An offline build tool ingests the upstream CSV (Comma-Separated Values) tables, composes Spanish multi-word tenses (`estar + gerundio`, `pretérito perfecto compuesto`), applies the slot-level regularity classifier and grammatical exclusions from Section 2, and emits a deterministic, versioned seed artifact committed (or packaged) with full attribution in [NOTICE](./NOTICE).
- **License boundary:** If any CC BY-SA 4.0 (Creative Commons Attribution-ShareAlike 4.0 International) dictionary extract (such as Wiktionary) is ever used as a supplementary source, those derivative data files must remain separated from Apache-2.0 source code and carry explicit CC BY-SA 4.0 attribution.

### 5.2 Quiz Question Dataset

- **Without-context questions:** Derived deterministically from the ground-truth `conjugations` table (one question per active conjugation slot, excluding European Portuguese reflexive verbs in _Futuro do indicativo_).
- **With-context questions:** Generated offline with LLM (Large Language Model) assistance and admitted into the dataset only after passing a four-stage automated verification pipeline plus manual sample review:
  1. **Ground-truth check:** Target blank answer matches `conjugations` (or a verified European Portuguese proclisis `answer_override`), with zero mesoclisis.
  2. **Regional dialect filter:** Rejects Brazilian Portuguese and Latin American Spanish lexical or grammatical markers.
  3. **CEFR vocabulary ceiling check:** Tokenizes and lemmatizes every non-target word in the sentence and verifies that every content word is at or below the question's CEFR level.
  4. **Unambiguity check:** A second-pass verifier inspects the blanked sentence and infinitive without seeing the answer, rejecting sentences where more than one tense-mood or grammatical person is plausibly valid.

## 6. Architecture and Database Schema

### 6.1 Backend Architecture

- **Binary crate only:** `projects/practice-language` is a single Rust binary crate (no `lib.rs`) member of the root Cargo workspace.
- **Core crates (minimal features enabled, default features disabled unless required):** `axum`, `tokio`, `tower-http` (`compression-gzip`), `rusqlite` (`bundled`), `sea-query` (`backend-sqlite`), `askama`, `serde`, `serde_json`, `toml`, `jiff`, `clap`, `sha2`, `getrandom`, `hex`, `tracing`, `tracing-subscriber`, and `lettre` (in Phase 6, with `rustls` and `webpki-roots`).
- **Deterministic PRNG (Pseudorandom Number Generator):** Question selection uses a self-contained pure-Rust PRNG (`SplitMix64` / `Xoshiro256++`) so seed reproducibility never drifts across external crate upgrades.
- **Pure-function business logic:** Conjugation classification, answer grading, deterministic question selection, and personal analytics are implemented as pure functions (zero database, file, network, or wall-clock I/O) and unit-tested with plain values. Invariant-carrying domain values use validating newtypes with private fields.
- **Embedded assets:** HTML templates (`askama`), CSS, JS, and PWA manifest assets are compiled into the binary and served with `Cache-Control: no-cache` and content-derived `ETag` headers.
- **Deployment:** Configured via command-line flags and a TOML (Tom's Obvious Minimal Language) file; listens on plain HTTP (Hypertext Transfer Protocol) behind a reverse proxy terminating TLS (Transport Layer Security) for HTTPS (Hypertext Transfer Protocol Secure).

### 6.2 SQLite Database Schema

All persistent state lives in one SQLite database file configured in WAL (Write-Ahead Logging) mode with `PRAGMA foreign_keys = ON` and `STRICT` tables. Every timestamp is stored as an `INTEGER` of seconds since the Unix epoch in UTC. Schema evolution uses numbered Rust migration functions built with `sea-query` and tracked by `PRAGMA user_version`; each migration verifies `PRAGMA foreign_key_check` before committing and is never modified after merging.

#### Reference tables (Phase 1 and Phase 2)

- `verbs`: `id INTEGER PRIMARY KEY`, `language_id INTEGER NOT NULL`, `infinitive TEXT NOT NULL`, `cefr_level INTEGER NOT NULL`, `stem_group INTEGER NOT NULL`, `is_reflexive INTEGER NOT NULL CHECK (is_reflexive IN (0, 1))`, `UNIQUE (language_id, infinitive)`.
- `conjugations`: `id INTEGER PRIMARY KEY`, `verb_id INTEGER NOT NULL REFERENCES verbs(id)`, `tense_mood_id INTEGER NOT NULL`, `person_number_id INTEGER NOT NULL`, `verb_category_id INTEGER NOT NULL`, `form TEXT NOT NULL`, `UNIQUE (verb_id, tense_mood_id, person_number_id)`.
- `questions`: `id INTEGER PRIMARY KEY`, `conjugation_id INTEGER NOT NULL REFERENCES conjugations(id)`, `mode INTEGER NOT NULL CHECK (mode IN (0, 1))`, `cefr_level INTEGER NOT NULL`, `sentence_before TEXT`, `sentence_after TEXT`, `answer_override TEXT`, `active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))`. Retired questions are marked `active = 0` rather than deleted so historical references remain intact.

#### Anonymous usage tables (Phase 5 — bounded size, zero personal data)

- `question_stats`: `question_id INTEGER PRIMARY KEY REFERENCES questions(id)`, `correct_count INTEGER NOT NULL DEFAULT 0`, `incorrect_count INTEGER NOT NULL DEFAULT 0`. Storage scales strictly as $O(\text{number of questions})$, never with total answers submitted.
- `global_stats`: `language_id INTEGER NOT NULL`, `utc_date TEXT NOT NULL`, `sessions_completed INTEGER NOT NULL DEFAULT 0`, `answers_correct INTEGER NOT NULL DEFAULT 0`, `answers_incorrect INTEGER NOT NULL DEFAULT 0`, `PRIMARY KEY (language_id, utc_date)` `WITHOUT ROWID`.

#### Named account and history tables (Phase 6 — independent of anonymous counters)

- `users`: `id INTEGER PRIMARY KEY`, `email TEXT NOT NULL UNIQUE`, `created_at INTEGER NOT NULL`.
- `login_tokens`: `token_hash BLOB PRIMARY KEY`, `email TEXT NOT NULL`, `expires_at INTEGER NOT NULL`, `consumed_at INTEGER`.
- `auth_sessions`: `token_hash BLOB PRIMARY KEY`, `user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE`, `csrf_token BLOB NOT NULL`, `created_at INTEGER NOT NULL`, `expires_at INTEGER NOT NULL`.
- `user_sessions`: `id INTEGER PRIMARY KEY`, `user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE`, `completed_at INTEGER NOT NULL`, `language_id INTEGER NOT NULL`, `mode INTEGER NOT NULL`, `cefr_max INTEGER NOT NULL`, `ignore_accents INTEGER NOT NULL`, `seed INTEGER NOT NULL`, `selected_categories_mask INTEGER NOT NULL`.
- `user_answers`: `session_id INTEGER NOT NULL REFERENCES user_sessions(id) ON DELETE CASCADE`, `question_id INTEGER NOT NULL REFERENCES questions(id)`, `is_correct INTEGER NOT NULL CHECK (is_correct IN (0, 1))`, `PRIMARY KEY (session_id, question_id)` `WITHOUT ROWID`.

## 7. Legal, Privacy, and Compliance

_This section summarizes engineering compliance controls assuming public availability in the EU (European Union) and globally; it is not formal legal counsel._

- **No cookie consent banner required:** Under Article 5(3) of the EU ePrivacy Directive (and national laws such as German TDDDG § 25), no cookie banner is required _assuming_ all four conditions hold:
  1. Zero third-party scripts, fonts, stylesheets, or analytics are loaded.
  2. Zero tracking cookies, browser storage identifiers, or device fingerprinting are used.
  3. The only cookies set are first-party, `HttpOnly`, `Secure`, `SameSite=Lax` cookies strictly necessary for authenticated login sessions and CSRF (Cross-Site Request Forgery) protection.
  4. Anonymous usage statistics are recorded strictly server-side as aggregate counters with zero IP addresses or user-agent strings persisted, governed by the user's explicit Option 9 control.
- **Privacy policy (`/privacy`, mandatory under GDPR (General Data Protection Regulation) Articles 13–14):** Public plain-text page linked in every page footer and on the login screen disclosing: operator identity and contact email (configured by the deployer), exact PII (Personally Identifiable Information) collected (email address and personal quiz history for logged-in accounts), data explicitly never stored (IP addresses, user agents, third-party trackers), legal basis (GDPR Article 6(1)(b) contract/requested service), retention period and backup expiration window, external sub-processors (hosting and SMTP provider), user statutory entitlements (access, rectification, erasure via **Delete account**, portability via **Download my data (JSON)**, and complaint to a supervisory authority), and minimum age of 16 years for account creation (GDPR Article 8; unauthenticated practice stores zero personal data).
- **Dataset credits (`/credits` and [NOTICE](./NOTICE)):** Lists every upstream dataset, author, version, license, and link required by copyright attribution terms.

## 8. SEO and PWA Design

_Assuming deployment over HTTPS on a public domain:_

- **Crawlable language-specific URLs (Uniform Resource Locators):** Dedicated indexable pages at `/`, `/pt-pt`, `/es-es`, `/stats`, `/privacy`, and `/credits`, rendered completely via SSR HTML on the initial HTTP response.
- **Semantic markup and language attributes:** Proper heading hierarchy (`<h1>` once per page), `<html lang>`, and `lang="pt-PT"` / `lang="es-ES"` attributes on native-language headings and example sentences.
- **Per-route metadata:** Unique `<title>`, `<meta name="description">`, Open Graph tags (`og:title`, `og:description`, `og:type`, `og:url`), and `<link rel="canonical">` on every public route so query parameters (such as shared seeds) do not create duplicate-content issues. Ephemeral or private routes (`/quiz/...`, `/login`, `/account`) emit `<meta name="robots" content="noindex, nofollow">`.
- **Structured data:** Minimal JSON-LD (JavaScript Object Notation for Linked Data) `LearningResource` / `WebApplication` block on `/` and language landing pages declaring `inLanguage`, CEFR levels, and `isAccessibleForFree: true`.
- **Crawler endpoints:** `/robots.txt` (allowing public routes and disallowing `/login`, `/account`, `/api/`, and active quiz sessions) and dynamically generated `/sitemap.xml`.
- **PWA manifest and mobile readiness:** `/manifest.webmanifest`, monochrome home-screen icons, minimal static-asset service worker, `gzip` compression, `ETag` caching, and zero layout shift.

## 9. Roadmap

Implementation is split into two parts, with every phase delivered as one PR (Pull Request) targeting the epic branch (`epic/practice-language`). The epic branch merges into `main` once Part I is complete and delivers a self-hostable quiz application.

### Part I: Minimal Self-Hostable Instance

#### Phase 0 — Toolchain, Workspace Wiring, and Specification (`PR 0`)

- **Deliverables:**
  - Add `projects/practice-language` as a binary crate member of the root Cargo workspace (`edition = "2024"`, `license = "Apache-2.0"`, minimal `src/main.rs` stub).
  - Author `projects/practice-language/README.md` (this specification and roadmap) and `projects/practice-language/NOTICE`.
- **Acceptance criteria:**
  - `just ci` passes with zero warnings across Nix, Rust, TOML, YAML (YAML Ain't Markup Language), Markdown, and Biome checks.
  - `cargo build -p practice-language` succeeds.
  - `README.md` documents all agreed linguistic, dataset, schema, visual, legal, SEO, and roadmap decisions with zero unresolved placeholders.

#### Phase 1 — Ground-Truth Dataset Pipeline and Database Core (`PR 1`)

- **Deliverables:**
  - Offline dataset-build tool ingesting Paralex (_VeLePor_, _VeLeSpa_) and official CEFR inventories (_Referencial Camões PLE_, _PCIC_), composing Spanish multi-word tenses (`estar + gerundio`, `pretérito perfecto compuesto`), including reflexive verbs, excluding `vós`, `vosotros / vosotras`, 1st-person plural imperative, and Portuguese mesoclisis, running the deterministic slot-level regularity classifier, and emitting a versioned seed artifact with exact upstream attributions in `NOTICE`.
  - SQLite database module (`rusqlite` with `bundled`, WAL mode, `STRICT` tables, `PRAGMA foreign_keys = ON`, `sea-query` numbered migrations): `verbs`, `conjugations`, and `questions` (deterministic without-context questions), plus idempotent startup seeding.
  - Pure-function domain types (validating newtypes) and answer grader (whitespace trimming, whitespace normalization, case folding, strict versus accent-ignored comparison).
- **Acceptance criteria:**
  - Specification-derived unit tests verify slot-level classification (including `pagar -> paguei` as recurring irregular and `pagaste`/`pagou` as regular `-ar`, Spanish multi-word tenses classified by the target verb, reflexive verbs requiring pronouns, absence of `vós`, `vosotros`, 1st-person plural imperative, and mesoclisis), strict versus accent-ignored grading (`falámos` versus `falamos`), and idempotent migrations.
  - Seeded database passes `PRAGMA foreign_key_check` with zero errors.
  - `just ci` passes.

#### Phase 2 — With-Context Question Dataset Pipeline (`PR 2`)

- **Deliverables:**
  - Offline LLM-assisted sentence generation and four-stage automated verification pipeline for A1–A2 European Portuguese and European Spanish fill-in-the-blank sentences (ground-truth check with European Portuguese proclisis `answer_override` and mesoclisis rejection, regional dialect filter, CEFR vocabulary ceiling check, and second-pass unambiguity check).
  - Import verified with-context questions into the versioned seed dataset and `questions` table.
- **Acceptance criteria:**
  - Automated verifier unit tests confirm rejection of mismatched answers, dialect violations, above-level vocabulary, mesoclisis, and ambiguous blanks.
  - Dataset integrity tests confirm verified with-context coverage across every active `(language, cefr_level, tense_mood, verb_category)` combination.
  - Manual audit of a random sample (at least 5% per language) passes naturalness and European dialect review.
  - `just ci` passes.

#### Phase 3 — Deterministic Quiz Engine and HTTP Server (`PR 3`)

- **Deliverables:**
  - Pure-function quiz generator using a self-contained deterministic PRNG (`SplitMix64` / `Xoshiro256++`): filters `questions` by Options 1 through 4 (cumulative CEFR ceiling and slot-level category selection), refuses to start with a clear error when fewer matching questions exist than the requested session length (`20`, `50`, `100`), and draws a duplicate-free sequence determined solely by `(options, seed)`.
  - Pure-function session grader computing per-question results and summary scores.
  - Monolith `axum` HTTP server (`clap` + TOML configuration), `/healthz`, embedded static assets (`ETag`, `Cache-Control: no-cache`), and quiz lifecycle routes requiring zero cookies and zero database writes for unauthenticated sessions.
- **Acceptance criteria:**
  - Pure-function unit tests verify seed determinism, random seed generation when empty, insufficient-question refusal, cumulative CEFR filtering, and slot-level category filtering.
  - HTTP integration tests exercise quiz creation, answer submission, refusal errors, and final grade summaries.
  - `just ci` passes.

#### Phase 4 — Minimal Text-Only UI, Agda Links, Quiz UX, and Mobile Responsiveness (`PR 4`)

- **Deliverables:**
  - `askama` HTML templates and embedded CSS implementing Section 4 (cream `#ffffee` background, `#000000` monospace text, Agda-wiki blue shadowed links and `button.link` controls, visited links remaining blue, zero animations).
  - Configurator screens (`/`, `/pt-pt`, `/es-es`) with dynamic language-specific conjugation matrix tables, cumulative CEFR checkbox locking (`A2` auto-checks and disables `A1`), session length presets (`20`, `50`, `100`), and collapsible "Advanced options" (`<details>`) holding ignore accents and random seed.
  - Duolingo-style quiz UX (User Experience): top progress indicator, centered question (pronoun and grammatical label in without-context mode; blanked sentence and infinitive in with-context mode), bottom keyboard text input with language-specific accented-character buttons preserving mobile focus, per-question feedback, and final review table.
  - Responsive phone and tablet layout with touch targets of at least 44 by 44 pixels.
- **Acceptance criteria:**
  - **Self-hosting milestone reached:** Running the compiled binary locally or on a server allows a user on desktop, phone, or tablet to configure and complete a Portuguese or Spanish quiz and review grades with zero third-party requests and zero cookies.
  - Automated DOM (Document Object Model) / JS checks verify cumulative CEFR locking, accent-button insertion, and quiz progression; CSS and JS pass Biome checks.
  - `just ci` passes.

### Part II: Full Public Release Features

#### Phase 5 — Anonymous Usage Statistics (`PR 5`)

- **Deliverables:**
  - Database migration adding `question_stats` and `global_stats`.
  - Option 9 ("Share anonymous usage data", defaulted to checked) inside the "Advanced options" collapsible.
  - Single-transaction aggregate increments on completed sessions when Option 9 is checked, persisting zero IP addresses, user agents, cookies, or per-answer timestamps.
  - Public `/stats` page (and highlights on `/`) displaying total sessions completed and total conjugations answered (correctly and incorrectly), broken down by language, tense-mood, and verb category (with no unique-user counter).
- **Acceptance criteria:**
  - Integration tests confirm increments occur when Option 9 is checked and zero writes occur when unchecked.
  - Unauthenticated quiz execution sets zero cookies and zero browser storage entries.
  - `just ci` passes.

#### Phase 6 — Optional Passwordless Email Accounts, Data Export, and Account Deletion (`PR 6`)

- **Deliverables:**
  - Database migration adding `users`, `login_tokens`, `auth_sessions`, `user_sessions` (including 8-byte `selected_categories_mask`), and `user_answers` (`WITHOUT ROWID`, no raw typed strings).
  - Reliable SMTP magic-link delivery via `lettre` (`rustls` + `webpki-roots` with database outbox retries) and in-memory-only rate limiting.
  - Completed-session persistence for logged-in users independent of Option 9 (partial abandoned sessions are not persisted).
  - `/account` controls for sign out, **Download my data (JSON)** (GDPR Article 20), and **Delete account** (`ON DELETE CASCADE`, enabling immediate re-registration with the identical email address).
- **Acceptance criteria:**
  - End-to-end tests (using an in-memory SMTP test sink) verify magic-link login, expiry, single-use consumption, session logging, Option 9 independence, JSON export completeness, and account deletion followed by immediate re-registration with the identical email address.
  - Security tests verify `HttpOnly`/`Secure`/`SameSite=Lax` cookies, CSRF enforcement, and zero secrets, emails, or IP addresses in logs.
  - `just ci` passes.

#### Phase 7 — Personal Analytics and Targeted Practice (`PR 7`)

- **Deliverables:**
  - Pure-function analytics module summarizing completed sessions (UTC timestamps and options) and per-user accuracy grouped by language, tense-mood, verb category, matrix entry, and individual verb.
  - Plain monospace analytics tables on `/account` with one-click **Practice weakest categories** links pre-populating the configurator.
- **Acceptance criteria:**
  - Pure-function unit tests verify empty history, multi-session aggregation, tie-breaking, and pre-filled configurator URLs.
  - Authorization tests confirm strict per-user isolation.
  - `just ci` passes.

#### Phase 8 — PWA Packaging, SEO Hardening, Legal Pages, and Credits (`PR 8`)

- **Deliverables:**
  - PWA assets: `/manifest.webmanifest`, monochrome home-screen icons, and a minimal static-asset service worker.
  - SEO infrastructure: per-route metadata, `<link rel="canonical">`, Open Graph tags, `noindex, nofollow` on quiz/login/account routes, JSON-LD (`LearningResource` / `WebApplication`), `/robots.txt`, and dynamic `/sitemap.xml`.
  - `/privacy` (GDPR Articles 13–14 policy with configurable operator contact information) and `/credits` (dataset licenses and attributions matching `NOTICE`), linked from every page footer.
- **Acceptance criteria:**
  - Integration tests verify `/robots.txt`, `/sitemap.xml`, `/manifest.webmanifest`, `/privacy`, `/credits`, canonical URLs, `noindex` rules on private routes, and valid JSON-LD payloads.
  - Zero third-party requests and zero tracking cookies (confirming no cookie banner is required).
  - `just ci` passes.

## 10. Deferred Features

The following features are intentionally outside the current roadmap and tracked here for future evaluation:

- **Multiple-choice input method (Option 6):** Deferred so initial drills prioritize active recall and spelling via keyboard typing.
- **Nix package derivation (`package.nix`):** Deferred; the application builds and runs directly via Cargo (`cargo run` / `cargo build --release`) or standard container builds (`Dockerfile`) without requiring Nix packaging.
- **CEFR B1 and B2 expansion:** Additional vocabulary and tense-moods (such as subjunctive and compound pluperfect) for European Portuguese and European Spanish.
- **Italian (`it-IT`) language support:** Grounded in Paralex _LeFFI_ and _Profilo della lingua italiana_.
- **Additional exercise categories:** Non-conjugation drills (such as translation from English or audio transcription) enabled by the broader `practice-language` scope.
- **Public per-verb conjugation reference pages:** Read-only pages (for example, `/pt-pt/verbs/falar`) generated from the ground-truth table for organic search discovery.
- **Offline-first PWA quiz execution:** Caching datasets locally in the browser for offline practice.
