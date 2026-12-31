import assert from "node:assert/strict";
import { test } from "node:test";
import { confirmPrivacy, privacyDraft } from "../src/privacyAnswers.ts";

test("only a new draft starts with all three switches on", () => {
  assert.deepEqual(privacyDraft(), {
    hasLocation: true,
    sharesUsage: true,
    sharesErrors: true,
    city: "",
  });
});

test("each switch can be restored independently, including when all are off", () => {
  for (const hasLocation of [true, false]) {
    for (const sharesUsage of [true, false]) {
      for (const sharesErrors of [true, false]) {
        const answers = { hasLocation, sharesUsage, sharesErrors };
        const draft = privacyDraft(answers);
        assert.deepEqual(draft, { ...answers, city: "" });
        assert.deepEqual(confirmPrivacy(draft), answers);
      }
    }
  }
});

test("a hidden city stays in the draft and returns when location is off again", () => {
  const answers = { hasLocation: false, sharesUsage: false, sharesErrors: true, place: { id: 1, label: "Montréal" } };
  const draft = { ...privacyDraft(answers), hasLocation: true };
  assert.deepEqual(confirmPrivacy(draft), {
    hasLocation: true,
    sharesUsage: false,
    sharesErrors: true,
  });
  assert.deepEqual(confirmPrivacy({ ...draft, hasLocation: false }), answers);
});

test("missing saved switches are off independently of new-form defaults", () => {
  assert.deepEqual(privacyDraft({}), { hasLocation: false, sharesUsage: false, sharesErrors: false, city: "" });
  assert.deepEqual(privacyDraft({ sharesErrors: true }), {
    hasLocation: false, sharesUsage: false, sharesErrors: true, city: "",
  });
});

test("only a current selection can leave the draft, even for an exact city name", () => {
  const answers = { hasLocation: false, sharesUsage: true, sharesErrors: false };
  const city = "Springfield";
  assert.deepEqual(confirmPrivacy({ ...answers, city: "  " }), answers);
  assert.equal(confirmPrivacy({ ...answers, city }), undefined);
  for (const id of [1, 2]) {
    const selected = { ...answers, place: { id, label: city } };
    const draft = privacyDraft(selected);
    assert.deepEqual(confirmPrivacy(draft), selected);
    assert.equal(confirmPrivacy({ ...draft, city: "New York" }), undefined);
    assert.deepEqual(confirmPrivacy({ ...draft, city: "" }), answers);
  }
});
