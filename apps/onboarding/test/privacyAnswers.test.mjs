import assert from "node:assert/strict";
import { test } from "node:test";
import { confirmPrivacy, privacyDraft } from "../src/privacyAnswers.ts";

const off = { isLocationOn: false, isUsageDataOn: false, areErrorReportsOn: false };
const first = { city: 1, name: "Springfield", latitude: 12.34, longitude: -56.78 };
const second = { city: 2, name: "Springfield", latitude: -9.87, longitude: 65.43 };

test("only a new draft starts with all three switches on", () => {
  assert.deepEqual(privacyDraft(), {
    isLocationOn: true,
    isUsageDataOn: true,
    areErrorReportsOn: true,
    cityName: "",
  });
});

test("each switch can be restored independently, including when all are off", () => {
  for (const isLocationOn of [true, false]) {
    for (const isUsageDataOn of [true, false]) {
      for (const areErrorReportsOn of [true, false]) {
        const answers = { isLocationOn, isUsageDataOn, areErrorReportsOn };
        const draft = privacyDraft(answers);
        assert.deepEqual(draft, { ...answers, cityName: "" });
        assert.deepEqual(confirmPrivacy(draft), answers);
      }
    }
  }
});

test("a hidden city stays in the draft and returns when location is off again", () => {
  const answers = { ...off, areErrorReportsOn: true, place: first };
  const draft = { ...privacyDraft(answers), isLocationOn: true };
  assert.deepEqual(confirmPrivacy(draft), { ...off, isLocationOn: true, areErrorReportsOn: true });
  assert.deepEqual(confirmPrivacy({ ...draft, isLocationOn: false }), answers);
  assert.deepEqual(privacyDraft({ ...answers, isLocationOn: true }), {
    ...off, isLocationOn: true, areErrorReportsOn: true, cityName: "",
  });
});

test("opening an unanswered account shows off without answering on its behalf", () => {
  const saved = Object.freeze({ isLocationOn: undefined, isUsageDataOn: false, areErrorReportsOn: undefined, place: undefined });
  assert.deepEqual(privacyDraft({}), { ...off, cityName: "" });
  assert.deepEqual(privacyDraft(saved), { ...off, cityName: "" });
  assert.deepEqual(privacyDraft({ ...saved, areErrorReportsOn: true }), { ...off, areErrorReportsOn: true, cityName: "" });
  assert.equal(saved.isLocationOn, undefined);
  assert.equal(saved.isUsageDataOn, false);
});

test("only the current selection can leave the draft, even for an exact city name", () => {
  const answers = { ...off, isUsageDataOn: true };
  assert.deepEqual(confirmPrivacy({ ...answers, cityName: "  " }), answers);
  assert.equal(confirmPrivacy({ ...answers, cityName: first.name }), undefined);
  for (const place of [first, second]) {
    const selected = { ...answers, place };
    const draft = privacyDraft(selected);
    assert.deepEqual(confirmPrivacy(draft), selected);
    assert.equal(confirmPrivacy({ ...draft, cityName: "Other town" }), undefined);
    assert.deepEqual(confirmPrivacy({ ...draft, cityName: "" }), answers);
  }
});

test("confirmation keeps only the chosen city's four account fields, never search or display details", () => {
  const choice = { ...first, country: "XX", region: "Lake", zone: "Etc/UTC" };
  const draft = { ...off, cityName: choice.name, place: choice, search: "Spring" };
  assert.deepEqual(confirmPrivacy(draft), { ...off, place: first });
});
