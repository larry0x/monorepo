(() => {
  /**
   * Enforces cumulative CEFR locking: checking A2 automatically checks and
   * disables A1 so A1 cannot be unchecked until A2 is unchecked first.
   * Returns "A2", "A1", or null if neither level is selected.
   */
  function syncCefrLocking(a1El, a2El) {
    if (a2El.checked) {
      a1El.checked = true;
      a1El.disabled = true;
      return "A2";
    }
    a1El.disabled = false;
    return a1El.checked ? "A1" : null;
  }

  /**
   * Inserts `ch` at the current cursor/selection range of `inputEl` and moves
   * the caret immediately after the inserted character.
   */
  function insertTextAtCursor(inputEl, ch) {
    const value = inputEl.value || "";
    const start =
      typeof inputEl.selectionStart === "number"
        ? inputEl.selectionStart
        : value.length;
    const end =
      typeof inputEl.selectionEnd === "number"
        ? inputEl.selectionEnd
        : value.length;
    inputEl.value = value.slice(0, start) + ch + value.slice(end);
    const nextPos = start + ch.length;
    if (typeof inputEl.setSelectionRange === "function") {
      inputEl.setSelectionRange(nextPos, nextPos);
    } else {
      inputEl.selectionStart = nextPos;
      inputEl.selectionEnd = nextPos;
    }
    return inputEl.value;
  }

  /**
   * Sums active question counts across all checked, enabled matrix checkboxes.
   */
  function computeTotalMatching(checkboxes) {
    let total = 0;
    for (const cb of checkboxes) {
      if (cb.checked && !cb.disabled) {
        const count = Number.parseInt(cb.dataset.count || "0", 10);
        if (Number.isFinite(count) && count > 0) {
          total += count;
        }
      }
    }
    return total;
  }

  /**
   * Pure state machine tracking question index, submitted answers, and
   * per-question feedback progression for a single quiz session.
   */
  function createQuizController(quizData) {
    const questions = Array.isArray(quizData.questions)
      ? quizData.questions
      : [];
    let index = 0;
    let phase = questions.length > 0 ? "answering" : "done";
    let correctCount = 0;
    let incorrectCount = 0;
    let lastFeedback = null;
    const answers = [];

    return {
      get quiz() {
        return quizData;
      },
      get index() {
        return index;
      },
      get phase() {
        return phase;
      },
      get correctCount() {
        return correctCount;
      },
      get incorrectCount() {
        return incorrectCount;
      },
      get lastFeedback() {
        return lastFeedback;
      },
      get answers() {
        return answers.slice();
      },
      currentQuestion() {
        return index < questions.length ? questions[index] : null;
      },
      recordFeedback(submittedAnswer, checkResult) {
        const q = this.currentQuestion();
        if (!q || phase !== "answering") {
          return false;
        }
        answers.push({
          question_id: q.question_id,
          answer: submittedAnswer,
        });
        if (checkResult.outcome === "correct") {
          correctCount += 1;
        } else {
          incorrectCount += 1;
        }
        lastFeedback = checkResult;
        phase = "feedback";
        return true;
      },
      advance() {
        if (phase !== "feedback") {
          return phase;
        }
        index += 1;
        lastFeedback = null;
        phase = index >= questions.length ? "done" : "answering";
        return phase;
      },
      isComplete() {
        return phase === "done";
      },
      progressPercent() {
        if (questions.length === 0) {
          return 0;
        }
        const completed = phase === "answering" ? index : index + 1;
        return Math.round(
          (Math.min(completed, questions.length) / questions.length) * 100,
        );
      },
    };
  }

  /**
   * Returns the explanatory sentence for the selected quiz mode.
   */
  function modeDescription(mode) {
    if (mode === "with_context") {
      return "Given the infinitive and an incomplete sentence, infer the required tense, mood, person, and number from context, and write the conjugated verb.";
    }
    return "Given the infinitive, tense and mood, subject pronoun, and grammatical person and number, write the conjugated verb.";
  }

  /**
   * Returns the ordered header breadcrumb segments for the current view.
   */
  function breadcrumbSegments(viewName) {
    if (viewName === "quiz" || viewName === "summary") {
      return [
        { text: "practice-language", href: "/" },
        {
          text: "Conjugations",
          href: "/conjugations",
          action: "return-config",
        },
        { text: "Quiz", href: null },
      ];
    }
    return [
      { text: "practice-language", href: "/" },
      { text: "Conjugations", href: null },
    ];
  }

  const api = {
    syncCefrLocking,
    insertTextAtCursor,
    computeTotalMatching,
    createQuizController,
    modeDescription,
    breadcrumbSegments,
  };

  if (typeof globalThis !== "undefined") {
    globalThis.PracticeLanguage = api;
  }
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  }

  function setHidden(el, hidden) {
    if (!el) {
      return;
    }
    el.hidden = hidden;
  }

  function initBrowserApp() {
    const configForm = document.getElementById("config-form");
    if (!configForm) {
      return;
    }

    const pageBreadcrumb = document.getElementById("page-breadcrumb");
    const viewConfig = document.getElementById("view-config");
    const viewQuiz = document.getElementById("view-quiz");
    const viewSummary = document.getElementById("view-summary");

    const a1Checkbox = document.getElementById("cefr-a1");
    const a2Checkbox = document.getElementById("cefr-a2");
    const a1Label = document.getElementById("cefr-a1-label");
    const modeDescriptionEl = document.getElementById("mode-description");
    const matrixBody = document.getElementById("matrix-body");
    const matrixTotal = document.getElementById("matrix-total");
    const configError = document.getElementById("config-error");
    const startBtn = document.getElementById("start-quiz-btn");
    const matrixRetryBtn = document.getElementById("matrix-retry-btn");
    const seedInput = document.getElementById("opt-seed");
    const ignoreAccentsInput = document.getElementById("opt-ignore-accents");

    const quizProgressText = document.getElementById("quiz-progress-text");
    const quizScoreText = document.getElementById("quiz-score-text");
    const quizSeedText = document.getElementById("quiz-seed-text");
    const quizProgressTrack = document.getElementById("quiz-progress-track");
    const quizProgressFill = document.getElementById("quiz-progress-fill");
    const quizPromptContainer = document.getElementById("quiz-prompt");
    const quizForm = document.getElementById("quiz-form");
    const quizAnswerInput = document.getElementById("quiz-answer");
    const quizActionBtn = document.getElementById("quiz-action-btn");
    const quizAccentKeypad = document.getElementById("accent-keypad");
    const quizFeedbackBox = document.getElementById("quiz-feedback");
    const quizFeedbackStatus = document.getElementById("quiz-feedback-status");
    const quizFeedbackDetail = document.getElementById("quiz-feedback-detail");
    const quizErrorBox = document.getElementById("quiz-error");

    const summaryScore = document.getElementById("summary-score");
    const summaryMeta = document.getElementById("summary-meta");
    const summaryBody = document.getElementById("summary-body");
    const summaryReplayBtn = document.getElementById("summary-replay-btn");
    const summaryNewBtn = document.getElementById("summary-new-btn");

    let activeController = null;
    let activeRequestOptions = null;
    let matrixRequestId = 0;
    let matrixState = "ready";
    let matrixLoadedKey = "";
    let matrixLastPreserve = false;
    let savedCategorySelection = null;
    let quizSessionId = 0;
    let quizAbortController = null;
    let busy = false;

    function getSelectedLanguage() {
      const checked = configForm.querySelector(
        'input[name="language"]:checked',
      );
      return checked ? checked.value : "portuguese-pt";
    }

    function languageToSlug(lang) {
      return lang === "spanish-es" ? "es-es" : "pt-pt";
    }

    function languageToBcp47(lang) {
      return lang === "spanish-es" ? "es-ES" : "pt-PT";
    }

    function getSelectedMode() {
      const checked = configForm.querySelector('input[name="mode"]:checked');
      return checked ? checked.value : "without_context";
    }

    function getSelectedLength() {
      const checked = configForm.querySelector('input[name="length"]:checked');
      return checked ? Number.parseInt(checked.value, 10) : 20;
    }

    function getMatrixCheckboxes() {
      return Array.from(
        matrixBody.querySelectorAll('input[type="checkbox"][data-tense]'),
      );
    }

    function getSelectedCategories() {
      const selected = [];
      for (const cb of getMatrixCheckboxes()) {
        if (cb.checked && !cb.disabled) {
          selected.push({
            tense: cb.dataset.tense,
            category: cb.dataset.category,
          });
        }
      }
      return selected;
    }

    function updateMatchingSummary() {
      const total = computeTotalMatching(getMatrixCheckboxes());
      matrixTotal.textContent = `Matching questions: ${total}`;
    }

    function snapshotCategorySelection() {
      const boxes = getMatrixCheckboxes();
      if (!boxes.some((cb) => !cb.disabled)) {
        return;
      }
      savedCategorySelection = new Set(
        getSelectedCategories().map((c) => `${c.tense}:${c.category}`),
      );
    }

    function showConfigError(msg) {
      if (!msg) {
        configError.textContent = "";
        setHidden(configError, true);
        return;
      }
      configError.textContent = msg;
      setHidden(configError, false);
    }

    function showQuizError(msg) {
      if (!msg) {
        quizErrorBox.textContent = "";
        setHidden(quizErrorBox, true);
        return;
      }
      quizErrorBox.textContent = msg;
      setHidden(quizErrorBox, false);
    }

    function renderBreadcrumb(viewName) {
      if (!pageBreadcrumb) {
        return;
      }
      pageBreadcrumb.textContent = "";
      const segments = breadcrumbSegments(viewName);
      segments.forEach((seg, idx) => {
        if (idx > 0) {
          pageBreadcrumb.appendChild(document.createTextNode(" > "));
        }
        if (seg.href) {
          const link = document.createElement("a");
          link.href = seg.href;
          link.textContent = seg.text;
          if (seg.action === "return-config") {
            link.id = "breadcrumb-conjugations";
            link.addEventListener("click", (event) => {
              if (
                event.button !== 0 ||
                event.metaKey ||
                event.ctrlKey ||
                event.shiftKey ||
                event.altKey
              ) {
                return;
              }
              event.preventDefault();
              cancelActiveQuiz();
              showView("config");
            });
          }
          pageBreadcrumb.appendChild(link);
        } else {
          pageBreadcrumb.appendChild(document.createTextNode(seg.text));
        }
      });
    }

    function showView(name) {
      setHidden(viewConfig, name !== "config");
      setHidden(viewQuiz, name !== "quiz");
      setHidden(viewSummary, name !== "summary");
      renderBreadcrumb(name);
    }

    function updateCefrUi() {
      const max = syncCefrLocking(a1Checkbox, a2Checkbox);
      if (a1Label) {
        a1Label.classList.toggle("is-locked", a1Checkbox.disabled);
      }
      return max;
    }

    function currentMatrixKey() {
      const cefrMax = updateCefrUi() || "";
      return `${getSelectedLanguage()}|${getSelectedMode()}|${cefrMax}`;
    }

    function syncStartAvailability() {
      const ready =
        matrixState === "ready" && matrixLoadedKey === currentMatrixKey();
      startBtn.disabled = busy || !ready;
      setHidden(matrixRetryBtn, matrixState !== "error");
    }

    function buildMatrixRows(metadata, previousSelection) {
      matrixBody.textContent = "";
      const bcp47 = metadata.bcp47;

      for (const row of metadata.tenses) {
        const tr = document.createElement("tr");

        const th = document.createElement("th");
        th.scope = "row";
        const rowBtn = document.createElement("button");
        rowBtn.type = "button";
        rowBtn.className = "link";
        rowBtn.lang = bcp47;
        rowBtn.dataset.toggleRow = row.tense;
        rowBtn.textContent = row.native_name;
        th.appendChild(rowBtn);
        tr.appendChild(th);

        for (const cell of row.counts) {
          const td = document.createElement("td");
          const label = document.createElement("label");
          label.className = "matrix-cell";

          const cb = document.createElement("input");
          cb.type = "checkbox";
          cb.dataset.tense = row.tense;
          cb.dataset.category = cell.category;
          cb.dataset.count = String(cell.available);

          const key = `${row.tense}:${cell.category}`;
          if (cell.available === 0) {
            cb.disabled = true;
            cb.checked = false;
            label.classList.add("is-empty");
          } else if (previousSelection === null) {
            cb.checked = true;
          } else {
            cb.checked = previousSelection.has(key);
          }

          const countSpan = document.createElement("span");
          countSpan.className = "cell-count";
          countSpan.textContent =
            cell.available === 0 ? "—" : `(${cell.available})`;

          label.appendChild(cb);
          label.appendChild(countSpan);
          td.appendChild(label);
          tr.appendChild(td);
        }

        matrixBody.appendChild(tr);
      }
      updateMatchingSummary();
    }

    function updateModeDescription() {
      if (modeDescriptionEl) {
        modeDescriptionEl.textContent = modeDescription(getSelectedMode());
      }
    }

    async function refreshMatrix(preserveSelection) {
      const reqId = ++matrixRequestId;
      const cefrMax = updateCefrUi();
      const targetKey = currentMatrixKey();
      matrixLastPreserve = preserveSelection;

      if (!cefrMax) {
        for (const cb of getMatrixCheckboxes()) {
          cb.dataset.count = "0";
          cb.checked = false;
          cb.disabled = true;
        }
        matrixLoadedKey = targetKey;
        matrixState = "ready";
        updateMatchingSummary();
        syncStartAvailability();
        return;
      }

      const slug = languageToSlug(getSelectedLanguage());
      const mode = getSelectedMode();
      const boxes = getMatrixCheckboxes();
      if (!preserveSelection) {
        savedCategorySelection = null;
      } else if (matrixState === "ready") {
        snapshotCategorySelection();
      }
      const prevSet = preserveSelection ? savedCategorySelection : null;

      matrixState = "loading";
      for (const cb of boxes) {
        cb.disabled = true;
      }
      matrixTotal.textContent = "Loading matching questions...";
      showConfigError("");
      syncStartAvailability();

      try {
        const resp = await fetch(
          `/api/languages/${slug}?mode=${encodeURIComponent(mode)}&cefr_max=${encodeURIComponent(cefrMax)}`,
        );
        if (reqId !== matrixRequestId) {
          return;
        }
        if (!resp.ok) {
          matrixState = "error";
          matrixTotal.textContent = "Failed to load matching questions.";
          showConfigError(
            "Unable to load available categories from server. Click Retry loading categories to try again.",
          );
          syncStartAvailability();
          return;
        }
        const metadata = await resp.json();
        if (reqId !== matrixRequestId) {
          return;
        }
        showConfigError("");
        buildMatrixRows(metadata, prevSet);
        if (savedCategorySelection === null) {
          snapshotCategorySelection();
        }
        matrixLoadedKey = targetKey;
        matrixState = "ready";
        syncStartAvailability();
      } catch (_err) {
        if (reqId === matrixRequestId) {
          matrixState = "error";
          matrixTotal.textContent = "Failed to load matching questions.";
          showConfigError(
            "Network error while loading language options. Click Retry loading categories to try again.",
          );
          syncStartAvailability();
        }
      }
    }

    function toggleGroup(checkboxes) {
      const enabled = checkboxes.filter((cb) => !cb.disabled);
      if (enabled.length === 0) {
        return;
      }
      const allChecked = enabled.every((cb) => cb.checked);
      for (const cb of enabled) {
        cb.checked = !allChecked;
      }
      snapshotCategorySelection();
      updateMatchingSummary();
    }

    function renderAccentKeypad(chars) {
      quizAccentKeypad.textContent = "";
      for (const ch of chars) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "accent-key";
        btn.textContent = ch;
        btn.setAttribute("aria-label", `Insert ${ch}`);

        const handleInsert = (event) => {
          event.preventDefault();
          if (quizAnswerInput.disabled) {
            return;
          }
          insertTextAtCursor(quizAnswerInput, ch);
          quizAnswerInput.focus();
        };

        btn.addEventListener("pointerdown", handleInsert);
        btn.addEventListener("click", (event) => {
          // Keyboard activation (Enter/Space on focused button) does not fire pointerdown.
          if (event.detail === 0) {
            handleInsert(event);
          }
        });

        quizAccentKeypad.appendChild(btn);
      }
    }

    function renderCurrentQuestion() {
      const q = activeController.currentQuestion();
      if (!q) {
        return;
      }
      const quiz = activeController.quiz;
      const total = quiz.questions.length;
      const currentNum = activeController.index + 1;
      const bcp47 = languageToBcp47(quiz.language);

      quizProgressText.textContent = `Question ${currentNum} / ${total}`;
      quizScoreText.textContent = `${activeController.correctCount} ✓ · ${activeController.incorrectCount} ✗`;
      quizSeedText.textContent = `Seed: ${quiz.seed}`;
      const pct = activeController.progressPercent();
      quizProgressFill.style.width = `${pct}%`;
      quizProgressTrack.setAttribute("aria-valuenow", String(pct));

      quizPromptContainer.textContent = "";
      const infP = document.createElement("p");
      infP.className = "prompt-infinitive";
      infP.lang = bcp47;
      infP.textContent = q.infinitive;
      quizPromptContainer.appendChild(infP);

      if (quiz.mode === "with_context") {
        const sentenceP = document.createElement("p");
        sentenceP.className = "prompt-sentence";
        sentenceP.lang = bcp47;
        sentenceP.appendChild(document.createTextNode(q.sentence_before || ""));
        const blank = document.createElement("span");
        blank.className = "blank-slot";
        blank.setAttribute("aria-label", "blank");
        blank.textContent = "\u00a0";
        sentenceP.appendChild(blank);
        sentenceP.appendChild(document.createTextNode(q.sentence_after || ""));
        quizPromptContainer.appendChild(sentenceP);
      } else {
        const tenseP = document.createElement("p");
        tenseP.className = "prompt-tense";
        tenseP.lang = bcp47;
        tenseP.textContent = q.tense_label;
        quizPromptContainer.appendChild(tenseP);

        if (q.person_pronoun && q.person_label) {
          const personP = document.createElement("p");
          personP.className = "prompt-person";
          personP.lang = bcp47;
          personP.textContent = `${q.person_pronoun} (${q.person_label})`;
          quizPromptContainer.appendChild(personP);
        }
      }

      quizAnswerInput.value = "";
      quizAnswerInput.disabled = false;
      quizActionBtn.textContent = "Check →";
      setHidden(quizFeedbackBox, true);
      quizFeedbackDetail.textContent = "";
      setHidden(quizFeedbackDetail, true);
      showQuizError("");
      quizAnswerInput.focus();
    }

    function renderSummary(summary) {
      const pct =
        summary.total > 0
          ? Math.round((summary.correct / summary.total) * 100)
          : 0;
      summaryScore.textContent = `Score: ${summary.correct} / ${summary.total} (${pct}%) — ${summary.correct} ✓ · ${summary.incorrect} ✗`;

      const modeLabel =
        summary.mode === "with_context" ? "With context" : "Without context";
      const accentLabel = summary.ignore_accents ? "Ignored" : "Strict";
      summaryMeta.textContent = `Mode: ${modeLabel} · CEFR: ${summary.cefr_max} · Accents: ${accentLabel} · Seed: ${summary.seed}`;

      summaryBody.textContent = "";
      const bcp47 = languageToBcp47(summary.language);
      summary.results.forEach((row, idx) => {
        const tr = document.createElement("tr");

        const tdNum = document.createElement("td");
        tdNum.textContent = String(idx + 1);
        tr.appendChild(tdNum);

        const tdPrompt = document.createElement("td");
        tdPrompt.lang = bcp47;
        if (summary.mode === "with_context") {
          tdPrompt.textContent = `${row.infinitive}: ${row.sentence_before || ""}___${row.sentence_after || ""}`;
        } else {
          const personPart =
            row.person_pronoun && row.person_label
              ? `, ${row.person_pronoun} (${row.person_label})`
              : "";
          tdPrompt.textContent = `${row.infinitive} — ${row.tense_label}${personPart}`;
        }
        tr.appendChild(tdPrompt);

        const tdSubmitted = document.createElement("td");
        tdSubmitted.lang = bcp47;
        tdSubmitted.textContent = row.submitted_answer || "—";
        tr.appendChild(tdSubmitted);

        const tdExpected = document.createElement("td");
        tdExpected.lang = bcp47;
        tdExpected.textContent = row.expected_answer;
        tr.appendChild(tdExpected);

        const tdResult = document.createElement("td");
        tdResult.className = "result-cell";
        tdResult.textContent = row.outcome === "correct" ? "✓" : "✗";
        tr.appendChild(tdResult);

        summaryBody.appendChild(tr);
      });

      showView("summary");
    }

    function beginQuizRequest() {
      if (quizAbortController) {
        quizAbortController.abort();
      }
      quizAbortController =
        typeof AbortController === "function" ? new AbortController() : null;
      return quizAbortController ? quizAbortController.signal : undefined;
    }

    function cancelActiveQuiz() {
      quizSessionId += 1;
      if (quizAbortController) {
        quizAbortController.abort();
        quizAbortController = null;
      }
      busy = false;
      quizActionBtn.disabled = false;
      activeController = null;
      syncStartAvailability();
    }

    async function startQuizWithOptions(requestPayload) {
      if (busy) {
        return;
      }
      const sessionId = ++quizSessionId;
      const signal = beginQuizRequest();
      busy = true;
      startBtn.disabled = true;
      showConfigError("");

      try {
        const resp = await fetch("/api/quizzes", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(requestPayload),
          signal,
        });
        if (sessionId !== quizSessionId) {
          return;
        }
        const payload = await resp.json();
        if (sessionId !== quizSessionId) {
          return;
        }
        if (!resp.ok) {
          showConfigError(payload.error || "Unable to start quiz.");
          return;
        }
        activeRequestOptions = {
          language: payload.language,
          mode: payload.mode,
          selected_categories: requestPayload.selected_categories,
          cefr_max: payload.cefr_max,
          length: payload.length,
          ignore_accents: payload.ignore_accents,
          seed: payload.seed,
        };
        activeController = createQuizController(payload);
        renderAccentKeypad(payload.accent_characters || []);
        showView("quiz");
        renderCurrentQuestion();
      } catch (_err) {
        if (sessionId === quizSessionId) {
          showConfigError("Network error while starting quiz.");
        }
      } finally {
        if (sessionId === quizSessionId) {
          quizAbortController = null;
          busy = false;
          syncStartAvailability();
        }
      }
    }

    async function finishAndGradeQuiz() {
      if (busy || !activeController || !activeRequestOptions) {
        return;
      }
      const sessionId = quizSessionId;
      const signal = beginQuizRequest();
      busy = true;
      quizActionBtn.disabled = true;
      showQuizError("");

      let shouldFocusRetry = false;
      try {
        const gradePayload = {
          ...activeRequestOptions,
          answers: activeController.answers,
        };
        const resp = await fetch("/api/quizzes/grade", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(gradePayload),
          signal,
        });
        if (sessionId !== quizSessionId) {
          return;
        }
        const summary = await resp.json();
        if (sessionId !== quizSessionId) {
          return;
        }
        if (!resp.ok) {
          showQuizError(summary.error || "Unable to grade completed quiz.");
          quizActionBtn.textContent = "Retry grading →";
          shouldFocusRetry = true;
          return;
        }
        renderSummary(summary);
      } catch (_err) {
        if (sessionId === quizSessionId) {
          showQuizError("Network error while grading quiz.");
          quizActionBtn.textContent = "Retry grading →";
          shouldFocusRetry = true;
        }
      } finally {
        if (sessionId === quizSessionId) {
          quizAbortController = null;
          busy = false;
          quizActionBtn.disabled = false;
          if (shouldFocusRetry) {
            quizActionBtn.focus();
          }
        }
      }
    }

    async function handleQuizSubmit(event) {
      event.preventDefault();
      if (busy || !activeController) {
        return;
      }

      if (activeController.phase === "done") {
        await finishAndGradeQuiz();
        return;
      }

      if (activeController.phase === "feedback") {
        const nextPhase = activeController.advance();
        if (nextPhase === "done") {
          await finishAndGradeQuiz();
        } else {
          renderCurrentQuestion();
        }
        return;
      }

      const q = activeController.currentQuestion();
      if (!q) {
        return;
      }
      const submitted = quizAnswerInput.value;
      const sessionId = quizSessionId;
      const signal = beginQuizRequest();
      busy = true;
      quizActionBtn.disabled = true;
      showQuizError("");

      let shouldFocusAction = false;
      try {
        const resp = await fetch("/api/quizzes/check", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            question_id: q.question_id,
            answer: submitted,
            ignore_accents: activeController.quiz.ignore_accents,
          }),
          signal,
        });
        if (sessionId !== quizSessionId) {
          return;
        }
        const result = await resp.json();
        if (sessionId !== quizSessionId) {
          return;
        }
        if (!resp.ok) {
          showQuizError(result.error || "Unable to check answer.");
          return;
        }

        activeController.recordFeedback(submitted, result);
        quizScoreText.textContent = `${activeController.correctCount} ✓ · ${activeController.incorrectCount} ✗`;
        const pct = activeController.progressPercent();
        quizProgressFill.style.width = `${pct}%`;
        quizProgressTrack.setAttribute("aria-valuenow", String(pct));

        const isCorrect = result.outcome === "correct";
        quizFeedbackStatus.textContent = isCorrect
          ? `✓ Correct: ${result.expected_answer}`
          : `✗ Incorrect — expected: ${result.expected_answer}`;
        if (isCorrect) {
          quizFeedbackDetail.textContent = "";
          setHidden(quizFeedbackDetail, true);
        } else {
          quizFeedbackDetail.textContent = `Your answer: ${submitted.trim() || "(empty)"}`;
          setHidden(quizFeedbackDetail, false);
        }
        setHidden(quizFeedbackBox, false);

        quizAnswerInput.disabled = true;
        const isLast =
          activeController.index + 1 >= activeController.quiz.questions.length;
        quizActionBtn.textContent = isLast ? "Finish & see grades →" : "Next →";
        shouldFocusAction = true;
      } catch (_err) {
        if (sessionId === quizSessionId) {
          showQuizError("Network error while checking answer.");
        }
      } finally {
        if (sessionId === quizSessionId) {
          quizAbortController = null;
          busy = false;
          quizActionBtn.disabled = false;
          if (shouldFocusAction) {
            quizActionBtn.focus();
          }
        }
      }
    }

    // Wire configurator events.
    a1Checkbox.addEventListener("change", () => {
      refreshMatrix(true);
    });
    a2Checkbox.addEventListener("change", () => {
      refreshMatrix(true);
    });

    for (const langRadio of configForm.querySelectorAll(
      'input[name="language"]',
    )) {
      langRadio.addEventListener("change", () => {
        const slug = languageToSlug(getSelectedLanguage());
        if (
          window.history &&
          typeof window.history.replaceState === "function"
        ) {
          window.history.replaceState(null, "", `/conjugations/${slug}`);
        }
        refreshMatrix(false);
      });
    }

    for (const modeRadio of configForm.querySelectorAll('input[name="mode"]')) {
      modeRadio.addEventListener("change", () => {
        updateModeDescription();
        refreshMatrix(true);
      });
    }

    matrixBody.addEventListener("change", (event) => {
      if (event.target?.matches('input[type="checkbox"]')) {
        snapshotCategorySelection();
        updateMatchingSummary();
      }
    });

    configForm.addEventListener("click", (event) => {
      const target = event.target;
      if (!(target instanceof HTMLElement)) {
        return;
      }
      if (matrixState !== "ready") {
        return;
      }
      if (target.id === "matrix-select-all") {
        for (const cb of getMatrixCheckboxes()) {
          if (!cb.disabled) {
            cb.checked = true;
          }
        }
        snapshotCategorySelection();
        updateMatchingSummary();
      } else if (target.id === "matrix-select-none") {
        for (const cb of getMatrixCheckboxes()) {
          if (!cb.disabled) {
            cb.checked = false;
          }
        }
        snapshotCategorySelection();
        updateMatchingSummary();
      } else if (target.dataset.toggleRow) {
        const rowBoxes = getMatrixCheckboxes().filter(
          (cb) => cb.dataset.tense === target.dataset.toggleRow,
        );
        toggleGroup(rowBoxes);
      } else if (target.dataset.toggleCol) {
        const colBoxes = getMatrixCheckboxes().filter(
          (cb) => cb.dataset.category === target.dataset.toggleCol,
        );
        toggleGroup(colBoxes);
      }
    });

    configForm.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (matrixState !== "ready" || matrixLoadedKey !== currentMatrixKey()) {
        showConfigError(
          matrixState === "error"
            ? "Categories failed to load. Click Retry loading categories first."
            : "Waiting for the conjugation table to finish loading.",
        );
        return;
      }
      const cefrMax = updateCefrUi();
      if (!cefrMax) {
        showConfigError("Select at least one CEFR vocabulary level.");
        return;
      }
      const selectedCategories = getSelectedCategories();
      if (selectedCategories.length === 0) {
        showConfigError(
          "Select at least one tense and verb category entry in the conjugation table.",
        );
        return;
      }
      await startQuizWithOptions({
        language: getSelectedLanguage(),
        mode: getSelectedMode(),
        selected_categories: selectedCategories,
        cefr_max: cefrMax,
        length: getSelectedLength(),
        ignore_accents: ignoreAccentsInput.checked,
        seed: seedInput.value.trim() || null,
      });
    });

    quizForm.addEventListener("submit", handleQuizSubmit);

    summaryReplayBtn.addEventListener("click", () => {
      if (activeRequestOptions) {
        startQuizWithOptions({
          ...activeRequestOptions,
          seed: String(activeRequestOptions.seed),
        });
      }
    });

    summaryNewBtn.addEventListener("click", () => {
      cancelActiveQuiz();
      showView("config");
    });

    if (matrixRetryBtn) {
      matrixRetryBtn.addEventListener("click", () => {
        refreshMatrix(matrixLastPreserve);
      });
    }

    // Initialize cumulative CEFR locking, mode text, and matching count from SSR HTML.
    updateCefrUi();
    updateModeDescription();
    matrixLoadedKey = currentMatrixKey();
    snapshotCategorySelection();
    updateMatchingSummary();
    syncStartAvailability();
  }

  if (typeof document !== "undefined") {
    if (document.readyState === "loading") {
      document.addEventListener("DOMContentLoaded", initBrowserApp);
    } else {
      initBrowserApp();
    }
  }
})();
