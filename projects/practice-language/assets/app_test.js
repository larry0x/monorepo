(() => {
  function assert(condition, message) {
    if (!condition) {
      throw new Error(`Assertion failed: ${message}`);
    }
  }

  function assertEq(actual, expected, message) {
    if (actual !== expected) {
      throw new Error(
        `Assertion failed (${message}): expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`,
      );
    }
  }

  const api = globalThis.PracticeLanguage;
  assert(api, "globalThis.PracticeLanguage must be defined by app.js");

  // 1. Cumulative CEFR locking: A2 auto-checks and disables A1; unchecking A2 re-enables A1.
  const a1 = { checked: true, disabled: false };
  const a2 = { checked: false, disabled: false };
  assertEq(api.syncCefrLocking(a1, a2), "A1", "initial A1 ceiling");
  assertEq(a1.disabled, false, "A1 enabled when A2 unchecked");

  a2.checked = true;
  a1.checked = false;
  assertEq(api.syncCefrLocking(a1, a2), "A2", "A2 ceiling when A2 checked");
  assertEq(a1.checked, true, "A1 auto-checked when A2 checked");
  assertEq(a1.disabled, true, "A1 disabled when A2 checked");

  a2.checked = false;
  assertEq(
    api.syncCefrLocking(a1, a2),
    "A1",
    "returns to A1 when A2 unchecked",
  );
  assertEq(a1.checked, true, "A1 remains checked after A2 unchecked");
  assertEq(a1.disabled, false, "A1 re-enabled when A2 unchecked");

  a1.checked = false;
  assertEq(
    api.syncCefrLocking(a1, a2),
    null,
    "null when neither level checked",
  );

  // 2. Accent-button insertion at cursor and selection replacement.
  const input = {
    value: "falmos",
    selectionStart: 3,
    selectionEnd: 3,
    setSelectionRange(start, end) {
      this.selectionStart = start;
      this.selectionEnd = end;
    },
  };
  api.insertTextAtCursor(input, "á");
  assertEq(input.value, "falámos", "inserts accented char at cursor");
  assertEq(input.selectionStart, 4, "caret advances after inserted char");
  assertEq(input.selectionEnd, 4, "selection collapses after inserted char");

  input.value = "estoy hablXndo";
  input.selectionStart = 10;
  input.selectionEnd = 11;
  api.insertTextAtCursor(input, "á");
  assertEq(input.value, "estoy hablándo", "replaces selected range");
  assertEq(input.selectionStart, 11, "caret after replaced selection");

  // 3. Matrix matching total sums only checked enabled checkboxes.
  const boxes = [
    { checked: true, disabled: false, dataset: { count: "15" } },
    { checked: true, disabled: true, dataset: { count: "10" } },
    { checked: false, disabled: false, dataset: { count: "20" } },
    { checked: true, disabled: false, dataset: { count: "8" } },
  ];
  assertEq(api.computeTotalMatching(boxes), 23, "sums checked enabled counts");

  // 4. Quiz progression controller state transitions, counts, and answers.
  const ctrl = api.createQuizController({
    seed: "9007199254740993",
    language: "portuguese-pt",
    mode: "without_context",
    ignore_accents: false,
    questions: [
      { question_id: 101, infinitive: "falar" },
      { question_id: 202, infinitive: "pagar" },
    ],
  });

  assertEq(ctrl.phase, "answering", "starts in answering phase");
  assertEq(ctrl.index, 0, "starts at question 0");
  assertEq(ctrl.progressPercent(), 0, "0% before first answer");
  assertEq(ctrl.currentQuestion().question_id, 101, "first question id");

  assert(
    ctrl.recordFeedback("falámos", {
      outcome: "correct",
      expected_answer: "falámos",
    }),
    "records first feedback",
  );
  assertEq(ctrl.phase, "feedback", "moves to feedback phase");
  assertEq(ctrl.correctCount, 1, "increments correct count");
  assertEq(ctrl.incorrectCount, 0, "keeps incorrect count at 0");
  assertEq(ctrl.progressPercent(), 50, "50% after first of two answered");

  assertEq(ctrl.advance(), "answering", "advances to second question");
  assertEq(ctrl.index, 1, "index is 1");
  assertEq(ctrl.currentQuestion().question_id, 202, "second question id");

  assert(
    ctrl.recordFeedback("pagei", {
      outcome: "incorrect",
      expected_answer: "paguei",
    }),
    "records second feedback",
  );
  assertEq(ctrl.correctCount, 1, "correct stays 1");
  assertEq(ctrl.incorrectCount, 1, "incorrect increments to 1");
  assertEq(ctrl.progressPercent(), 100, "100% after second answered");

  assertEq(ctrl.advance(), "done", "transitions to done after last question");
  assertEq(ctrl.isComplete(), true, "controller reports complete");
  assertEq(ctrl.answers.length, 2, "recorded two answers");
  assertEq(ctrl.answers[0].question_id, 101, "first recorded question id");
  assertEq(ctrl.answers[0].answer, "falámos", "first recorded answer");
  assertEq(ctrl.answers[1].question_id, 202, "second recorded question id");
  assertEq(ctrl.answers[1].answer, "pagei", "second recorded answer");

  // Once in the done phase, answers remain intact for retryable final grading.
  assertEq(ctrl.phase, "done", "remains in done phase for retry");
  assertEq(
    ctrl.answers.length,
    2,
    "retains all answers across grading retries",
  );

  // 5. Dynamic mode description matches selected mode.
  assert(
    api.modeDescription("without_context").includes("subject pronoun"),
    "without_context description mentions subject pronoun",
  );
  assert(
    api.modeDescription("with_context").includes("incomplete sentence"),
    "with_context description mentions incomplete sentence",
  );

  // 6. Header breadcrumb segments for configurator vs active quiz.
  const cfgCrumbs = api.breadcrumbSegments("config");
  assertEq(cfgCrumbs.length, 2, "configurator has 2 breadcrumb segments");
  assertEq(cfgCrumbs[0].text, "practice-language", "first segment title");
  assertEq(cfgCrumbs[0].href, "/", "first segment links to landing page");
  assertEq(cfgCrumbs[1].text, "Conjugations", "second segment title");
  assertEq(
    cfgCrumbs[1].href,
    null,
    "current Conjugations segment is not a link",
  );

  const quizCrumbs = api.breadcrumbSegments("quiz");
  assertEq(quizCrumbs.length, 3, "quiz has 3 breadcrumb segments");
  assertEq(quizCrumbs[0].href, "/", "quiz breadcrumb links to landing page");
  assertEq(
    quizCrumbs[1].href,
    "/conjugations",
    "quiz Conjugations breadcrumb links to /conjugations",
  );
  assertEq(quizCrumbs[2].text, "Quiz", "third segment title");
  assertEq(quizCrumbs[2].href, null, "current Quiz segment is not a link");
})();
