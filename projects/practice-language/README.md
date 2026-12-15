# practice-language

This file is the specification for `practice-language`, a web application for learning verb conjugations (and, in future extensions, additional language-practice exercises).

## 1. Objectives and Properties

`practice-language` provides focused, distraction-free verb conjugation drills on the web.

- **Web-only, responsive, installable as a PWA (Progressive Web App):** No native desktop or mobile clients. The layout adapts to phone, tablet, and desktop screens so mobile users can add the application to their home screen as a PWA.
- **Single Rust monolith binary:** One executable serves SSR (Server-Side Rendering) HTML (Hypertext Markup Language) pages, embedded CSS (Cascading Style Sheets), embedded minimal vanilla JS (JavaScript), and an embedded SQLite database (`rusqlite` with the `bundled` feature). No external database server and no Node.js runtime are required.
- **Zero third-party runtime dependencies:** Pages load nothing from external origins — no web fonts, external scripts, external stylesheets, analytics trackers, or CDNs (Content Delivery Networks).
- **Minimal text-only visual style:** Retro 1990s web layout (monospace typography, cream background, plain semantic tables, Unicode symbols instead of icon fonts or SVG (Scalable Vector Graphics) UI (User Interface) icons, zero animations, zero transitions) with blue shadowed links without underlines.
- **Reproducible quiz sessions:** Given identical quiz configuration options and an identical random seed, the server produces the identical ordered sequence of questions, _assuming_ the underlying dataset version has not changed.
- **Privacy by design:** Unauthenticated sessions set zero cookies and persist zero IP (Internet Protocol) addresses or user-agent strings. Anonymous aggregate statistics are bounded in storage size and contain zero user or session identifiers. Optional user accounts support self-service data export and full account deletion with immediate email re-registration.
- **Open-source licensing:** Application source code is licensed under Apache-2.0 (Apache License 2.0). Upstream linguistic dataset licenses and attributions are tracked in [NOTICE](./NOTICE) (when data is distributed in the repository) and exposed on `/credits`.

## 2. Linguistic Scope and Rules

### 2.1 Initial Languages and CEFR Levels

The initial scope covers CEFR (Common European Framework of Reference for Languages) levels **A1** and **A2** for:

- **European Portuguese (`pt-PT`)**
- **European Spanish (`es-ES`)**

The data model and codebase are designed to expand later to CEFR **B1** and **B2** and to additional languages (starting with **Italian (`it-IT`)**, and additional languages such as German or Dutch in the future).

### 2.2 Orthographic Standards

- **European Portuguese:** **AO90 (Acordo Ortográfico da Língua Portuguesa de 1990)** consistently (for example, _para_ without an acute accent for 3rd-person singular present of _parar_, and _atuar_ rather than _actuar_). European Portuguese _pretérito perfeito simples_ 1st-person plural retains the standard acute accent (_falámos_).
- **European Spanish:** **Post-2010 RAE (Real Academia Española) orthography** (monosyllabic verb forms such as _fui_, _fue_, _dio_, _vio_, _rio_, and _guio_ take no written accent mark).

### 2.3 Grammatical Person Slots

Both _vós_ (European Portuguese) and _vosotros_ / _vosotras_ (European Spanish) are omitted.

**Standard tenses (5 person slots):**

| Person and number | European Portuguese (`pt-PT`) | European Spanish (`es-ES`) |
| --- | --- | --- |
| 1st-person singular | _eu_ | _yo_ |
| 2nd-person singular | _tu_ | _tú_ |
| 3rd-person singular | _ele_ / _ela_ / _você_ | _él_ / _ella_ / _usted_ |
| 1st-person plural | _nós_ | _nosotros_ / _nosotras_ |
| 3rd-person plural | _eles_ / _elas_ / _vocês_ | _ellos_ / _ellas_ / _ustedes_ |

**_Imperativo afirmativo_ (3 person slots):**

1st-person singular does not exist in the imperative, and 1st-person plural (_nós_ in Portuguese, _nosotros_ / _nosotras_ in Spanish) is omitted because everyday spoken usage overwhelmingly uses periphrastic _vamos_ + infinitive / _vamos a_ + infinitive.

| Person and number | European Portuguese (`pt-PT`) | European Spanish (`es-ES`) |
| --- | --- | --- |
| 2nd-person singular | _tu_ | _tú_ |
| 3rd-person singular (formal) | _você_ | _usted_ |
| 3rd-person plural (formal) | _vocês_ | _ustedes_ |

### 2.4 Tense-Mood Rows (Native-Language Labels)

Conjugation row names are always displayed in the target language rather than in English, and the available rows differ by language.

- **European Portuguese (`pt-PT`, A1–A2):**
  1. _Presente do indicativo_
  2. _Pretérito perfeito simples_
  3. _Pretérito imperfeito_
  4. _Imperativo afirmativo_
  5. _Futuro do indicativo_

  _Notes for European Portuguese:_ The gerund is omitted because standard European Portuguese uses _estar a_ + infinitive rather than the gerund. Periphrastic _ir_ + infinitive (_vou falar_) is omitted as a conjugation row because the target verb remains in the unchanged infinitive. With-context sentences targeting synthetic _Futuro do indicativo_ use contexts natural to European Portuguese (such as epistemic supposition or formal announcements).

- **European Spanish (`es-ES`, A1–A2):**
  1. _Presente de indicativo_
  2. _Estar + gerundio_ (the user types both the conjugated form of _estar_ and the gerund of the target verb, for example, _estoy hablando_ or _estás durmiendo_)
  3. _Pretérito perfecto compuesto_ (the user types both the conjugated form of _haber_ and the past participle, for example, _he hablado_ or _has escrito_)
  4. _Pretérito indefinido_
  5. _Pretérito imperfecto_
  6. _Futuro simple_
  7. _Imperativo afirmativo_

### 2.5 Verb Regularity Categories (Slot-Level Classification)

The conjugation configurator displays a table whose rows are tense-moods and whose columns are five verb categories:

1. Regular _-ar_ verbs
2. Regular _-er_ verbs
3. Regular _-ir_ verbs
4. Recurring irregular verbs (orthographic or stem-changing rules shared across multiple verbs, such as Portuguese _-gar_ -> _-guei_ in _pagar_ -> _paguei_ and _chegar_ -> _cheguei_, or Spanish _e_ -> _ie_, _o_ -> _ue_, _e_ -> _i_, _-gar_ / _-car_ / _-zar_, _-cer_ -> _-zco_)
5. Non-recurring irregular verbs (idiosyncratic conjugations unique to an individual verb, such as _ser_, _ir_, _ter_, _estar_, _pôr_, _fazer_)

Classification is evaluated at the **individual conjugation-slot level** `(verb, tense_mood, person_number)`:

- Example: for European Portuguese _pagar_ in _Pretérito perfeito simples_, the 1st-person singular slot (_paguei_) is classified as **recurring irregular**, whereas _pagaste_, _pagou_, _pagámos_, and _pagaram_ are classified as **regular _-ar_**. If a user checks only (_Pretérito perfeito simples_, Recurring irregular) and unchecks (_Pretérito perfeito simples_, Regular _-ar_), _paguei_ is eligible to appear and _pagaste_, _pagou_, _pagámos_, and _pagaram_ are excluded.
- **Spanish multi-word tenses (_estar + gerundio_ and _pretérito perfecto compuesto_):** Classified strictly by the regularity of the **target verb's gerund or past participle** (for example, _estoy hablando_ is regular _-ar_, _estoy durmiendo_ is recurring irregular, and _he escrito_ is non-recurring irregular), never by the auxiliary verbs _estar_ or _haber_.

### 2.6 Reflexive Verbs and Grammatical Exclusions

- **Reflexive / pronominal verbs are included in A1–A2:** The user must type the reflexive pronoun together with the conjugated verb (for example, _levanto-me_, _não me levanto_, _me levanto_, _levántate_).
- **Mesoclisis is excluded:** European Portuguese mesoclisis (for example, _levantar-me-ei_) is never quizzed. No without-context questions are activated for European Portuguese reflexive verbs in _Futuro do indicativo_, and the with-context sentence pipeline explicitly excludes sentences that would trigger mesoclisis.
- **European Portuguese proclisis in with-context mode:** The `conjugations` table stores the canonical standalone form (enclisis for European Portuguese reflexive verbs, such as _levanto-me_). When a European Portuguese with-context sentence contains a syntactic proclisis trigger (such as negation _não_), the corresponding row in `questions` stores `answer_override` with the proclitic form (for example, _me levanto_), and grading compares against `COALESCE(questions.answer_override, conjugations.form)`.
- **Impersonal and defective verbs:** Weather and impersonal verbs (_chover_, _llover_, _nevar_) are quizzed only in 3rd-person singular. Defective verbs exclude non-existent or archaic slots (for example, Spanish _soler_ lacks future and imperative; Portuguese _abolir_ and _falir_ lack 1st-person singular present indicative).
- **Exclusions reserved for future B1–B2 and Italian expansions:**
  - European Portuguese: exclude literary _pretérito mais-que-perfeito simples_ (_falara_; use compound _tinha falado_ instead). Retain _futuro do conjuntivo_ (_quando eu falar_), which is used daily in Portugal.
  - European Spanish: exclude archaic _futuro de subjuntivo_ (_hablare_), _futuro compuesto de subjuntivo_, and literary _pretérito anterior_ (_hube hablado_).
  - Future Italian: exclude literary _trapassato remoto_ (_ebbi parlato_) and archaic third-person subject pronouns (_egli_, _ella_, _esso_, _essa_, _essi_, _esse_, replaced by _lui_, _lei_, _loro_).

## 3. User Experience and Application Flow

### 3.1 Landing and Configurator Pages (`/`, `/conjugations`, `/conjugations/pt-pt`, `/conjugations/es-es`)

The landing page (`/`) displays an unordered list of available practice exercises (currently linking to `/conjugations`) with a plain header title (`practice-language`). The conjugation configurator (`/conjugations`) uses a breadcrumb header (`practice-language > Conjugations`, expanding to `practice-language > Conjugations > Quiz` during an active quiz) and presents the following options before the **Start quiz** action control:

1. **Language:** European Portuguese or European Spanish. Switching languages dynamically updates the conjugation table rows, native-language labels, and accent keypad configuration.
2. **Mode:**
   - **Without context:** Displays the infinitive, the target tense-mood name in the native language, and **both** the subject pronoun and the grammatical label (for example, _eu (1.ª pessoa do singular)_).
   - **With context:** Displays the infinitive and a sentence containing a blank where the conjugated verb belongs; the user infers the required conjugation from sentence cues.
3. **Conjugation table:** Matrix of tense-mood rows by verb-category columns with an individual checkbox in every active table entry (plus convenience toggles for selecting or clearing an entire row or column).
4. **CEFR vocabulary level:** Cumulative ceiling (`A1`, `A2`, with `B1`, `B2` planned). Selecting `A2` automatically checks and disables `A1` so `A1` cannot be unchecked unless `A2` is unchecked first. Both the target verb and every non-target word in with-context sentences stay within the chosen CEFR ceiling.
5. **Session length:** Preset choices of **20**, **50**, or **100** questions. If fewer active questions match Options 1 through 4 than the requested session length, the backend refuses to start the quiz and returns a clear error message.
6. **Input method:** Keyboard typing only.
7. **Advanced options:**
   - **Ignore accents:** Toggle accepting unaccented characters as equivalent to accented characters (for example, accepting _falamos_ when the strict answer is _falámos_).
   - **Random seed:** Optional integer or string seed used to select the question sequence deterministically from the matching pool. Leaving the input empty causes the backend to generate a random seed.
   - **Share anonymous usage data:** Checkbox defaulted to checked.

### 3.2 Quiz Screen

- **Layout:** Top progress indicator, centered question prompt, bottom text input accompanied by language-specific accented-character buttons (for example, _á_, _à_, _â_, _ã_, _ç_, _é_, _ê_, _í_, _ó_, _ô_, _õ_, _ú_ for European Portuguese; _á_, _é_, _í_, _ñ_, _ó_, _ú_, _ü_ for European Spanish). Pressing an accented-character button inserts the character at the current cursor position without dismissing the mobile on-screen keyboard.
- **Grading:** Leading and trailing whitespace are trimmed, internal whitespace runs are normalized to a single space (for multi-word answers such as _estoy hablando_ or _me levanto_), and comparison is case-insensitive. When **Ignore accents** is enabled, Unicode NFD (Normalization Form Canonical Decomposition) strips combining diacritical marks from both expected and submitted strings before comparison.
- **Feedback and summary:** Immediate per-question feedback showing whether the answer was correct and displaying the canonical expected answer, followed by an end-of-session grade and full question-by-question review table.

### 3.3 Optional Accounts and Personal Analytics

- **Passwordless email authentication:** Users enter an email address and receive a single-use expiring login link over SMTP (Simple Mail Transfer Protocol).
- **Session history:** For authenticated users, every **completed** quiz session is persisted (abandoned or incomplete sessions are discarded). Stored data records the UTC (Coordinated Universal Time) timestamp, session configuration options, and `(question_id, is_correct)` per question (without storing raw typed input text). Personal logging operates independently of the anonymous usage data checkbox.
- **Weakness analytics:** Plain tables on `/account` summarize accuracy and error counts by language, tense-mood, verb category, matrix entry, and individual verb, with one-click links that pre-populate the configurator with the user's highest-error categories.
- **Data portability and account deletion:** `/account` provides **Download my data (JSON)** (JavaScript Object Notation) and **Delete account**. Deleting an account deletes the user record and cascades across all personal sessions, answers, and login tokens in a single transaction, immediately allowing a new account to be opened with the identical email address.

## 4. Visual Style

The application adopts a minimal, text-only 1990s web aesthetic:

- **Typography and color:** `background-color: #ffffee`, `color: #000000`, `font-family: monospace`, `font-size: 1rem` on `body` (explicit `1rem` avoids browser shrinkage of default monospace sizes), `font: inherit` on form controls.
- **Layout:** Centered `<main>` column (`max-width: 760px`), `scrollbar-gutter: stable` on `html`, plain semantic HTML tables, `1px solid #000000` borders where grouping is needed, zero animations, zero transitions, and Unicode symbols only (zero SVG UI icons or icon fonts).
- **Links (`<a>`) and action controls (`button.link`):** Blue text (`#0000ee`), zero underline (`text-decoration: none`), no `text-shadow` at rest, and a subtle blue `text-shadow` on `:hover` and `:focus-visible`. Visited links (`a:visited`) remain blue with the identical hover shadow. Buttons acting as text controls (`button.link`) share the exact same styling as `<a>`.
- **Mobile and tablet ergonomics:** Responsive `<meta name="viewport" content="width=device-width, initial-scale=1">` and interactive touch targets (checkboxes, accented-character buttons, submit controls) of at least 44 by 44 pixels on touch devices.

## 5. Datasets and Offline Build Pipelines

### 5.1 Ground-Truth Conjugation Dataset

- **Clean-room morphological generation:** Because academic Paralex lexicons (_VeLePor_ 2.0.2 and _VeLeSpa_) distribute phonemic transcriptions (`phon_form`) without orthographic spellings (`orth_form`), the application generates orthographic ground-truth paradigms deterministically from clean-room Apache-2.0 morphological rules and curated CEFR A1–A2 verb inventories anchored on _Referencial Camões PLE (Português Língua Estrangeira)_ and _PCIC (Plan Curricular del Instituto Cervantes)_.
- **Offline verification:** Generated orthographic forms are cross-checked offline against independent morphological references (Paralex lexeme tables and UniMorph) to eliminate spelling, accent, and stem-change errors without redistributing copyleft dictionary files in the repository.
- **Deterministic classification:** The offline `dataset-builder` tool composes Spanish multi-word tenses (_estar + gerundio_, _pretérito perfecto compuesto_), applies the slot-level regularity classifier and grammatical exclusions from Section 2, and populates the SQLite database idempotently. Upstream attributions are added to [NOTICE](./NOTICE) (for any third-party data redistributed in the repository) and `/credits` as sources are integrated.

### 5.2 Quiz Question Dataset

- **Without-context questions:** Derived deterministically from the ground-truth `conjugations` table (one question per active conjugation slot, excluding European Portuguese reflexive verbs in _Futuro do indicativo_).
- **With-context questions:** Generated offline with LLM (Large Language Model) assistance and admitted into the dataset only after passing a four-stage automated verification pipeline plus manual sample review:
  1. **Ground-truth check:** Target blank answer matches `conjugations` (or a verified European Portuguese proclisis `answer_override`), with zero mesoclisis.
  2. **Regional dialect filter:** Rejects Brazilian Portuguese and Latin American Spanish lexical or grammatical markers.
  3. **CEFR vocabulary ceiling check:** Tokenizes and lemmatizes every non-target word in the sentence and verifies that every content word is at or below the question's CEFR level.
  4. **Unambiguity check:** A second-pass verifier inspects the blanked sentence and infinitive without seeing the answer, rejecting sentences where more than one tense-mood or grammatical person is plausibly valid.

## 6. Architecture and Database Schema

### 6.1 Backend Architecture

- **Package layout:** `projects/practice-language` (`publish = false`, member of the root Cargo workspace) builds two binaries sharing internal modules via `src/lib.rs`:
  - `practice-language`: the runtime HTTP (Hypertext Transfer Protocol) server. Embeds HTML templates (`askama`), CSS, JS, and PWA manifest assets; embeds zero question dataset bytes and performs zero dataset seeding at runtime.
  - `dataset-builder`: the offline dataset-builder tool used to populate `verbs`, `conjugations`, and without-context `questions`, and to run the four-stage automated verifier and import external with-context question files directly into the SQLite database. The production SQLite database is not committed to the repository.
- **Core crates (minimal features enabled, default features disabled unless required):** `axum`, `tokio`, `tower-http` (`compression-gzip`), `rusqlite` (`bundled`), `sea-query` (`backend-sqlite`), `askama`, `serde`, `serde_json`, `toml`, `jiff`, `clap`, `sha2`, `getrandom`, `hex`, `tracing`, `tracing-subscriber`, and `lettre` (with `rustls` and `webpki-roots`).
- **Deterministic PRNG (Pseudorandom Number Generator):** Question selection uses a self-contained pure-Rust PRNG (`SplitMix64` / `Xoshiro256++`) so seed reproducibility never drifts across external crate upgrades.
- **Pure-function business logic:** Conjugation classification, answer grading, deterministic question selection, XDG (X Desktop Group) path resolution, and personal analytics are implemented as pure functions (zero database, file, network, or wall-clock I/O) and unit-tested with plain values. Invariant-carrying domain values use validating newtypes with private fields.
- **Embedded web assets:** HTML templates (`askama`), CSS, JS, and PWA manifest assets are compiled into the runtime binary and served with `Cache-Control: no-cache` and content-derived `ETag` headers.
- **Configuration, data paths, and deployment:** Follows the XDG Base Directory specification by default — configuration at `${XDG_CONFIG_HOME:-$HOME/.config}/practice-language/config.toml` and persistent SQLite database at `${XDG_DATA_HOME:-$HOME/.local/share}/practice-language/practice-language.sqlite3` — both overridable via command-line flags. The server listens on plain HTTP behind a reverse proxy terminating TLS (Transport Layer Security) for HTTPS (Hypertext Transfer Protocol Secure).

### 6.2 SQLite Database Schema

All persistent state lives in one SQLite database file configured in WAL (Write-Ahead Logging) mode with `PRAGMA foreign_keys = ON` and `STRICT` tables. Every timestamp is stored as an `INTEGER` of seconds since the Unix epoch in UTC. Schema evolution uses numbered Rust migration functions built with `sea-query` and tracked by `PRAGMA user_version`; each migration verifies `PRAGMA foreign_key_check` before committing and is never modified after merging.

#### Reference tables

- `verbs`: `id INTEGER PRIMARY KEY`, `language_id INTEGER NOT NULL`, `infinitive TEXT NOT NULL`, `cefr_level INTEGER NOT NULL`, `stem_group INTEGER NOT NULL`, `is_reflexive INTEGER NOT NULL CHECK (is_reflexive IN (0, 1))`, `UNIQUE (language_id, infinitive)`.
- `conjugations`: `id INTEGER PRIMARY KEY`, `verb_id INTEGER NOT NULL REFERENCES verbs(id)`, `tense_mood_id INTEGER NOT NULL`, `person_number_id INTEGER NOT NULL`, `verb_category_id INTEGER NOT NULL`, `form TEXT NOT NULL`, `UNIQUE (verb_id, tense_mood_id, person_number_id)`.
- `questions`: `id INTEGER PRIMARY KEY`, `conjugation_id INTEGER NOT NULL REFERENCES conjugations(id)`, `mode INTEGER NOT NULL CHECK (mode IN (0, 1))`, `cefr_level INTEGER NOT NULL`, `sentence_before TEXT`, `sentence_after TEXT`, `answer_override TEXT`, `active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))`. Retired questions are marked `active = 0` rather than deleted so historical references remain intact.

#### Anonymous usage tables (bounded size, zero personal data)

- `question_stats`: `question_id INTEGER PRIMARY KEY REFERENCES questions(id)`, `correct_count INTEGER NOT NULL DEFAULT 0`, `incorrect_count INTEGER NOT NULL DEFAULT 0`. Storage scales strictly as $O(\text{number of questions})$, never with total answers submitted.
- `global_stats`: `language_id INTEGER NOT NULL`, `utc_date TEXT NOT NULL`, `sessions_completed INTEGER NOT NULL DEFAULT 0`, `answers_correct INTEGER NOT NULL DEFAULT 0`, `answers_incorrect INTEGER NOT NULL DEFAULT 0`, `PRIMARY KEY (language_id, utc_date)` `WITHOUT ROWID`.

#### Named account and history tables (independent of anonymous counters)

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
