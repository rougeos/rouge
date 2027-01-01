import assert from "node:assert/strict";
import { test } from "node:test";
import { act, createElement as h } from "react";
import {
  ComputerSetup, computer, computerDraft, currentLanguage, fake, Fakes, ids, nodes, render,
  send, setLanguage, useComputerSetup, Window,
} from "./setupHost.mjs";

const keyboard = { layout: "ch", variant: "fr" };
const layouts = [
  { layout: "us", variant: "", name: "English (US)", englishName: "English (US)" },
  { ...keyboard, name: "French (Switzerland)", englishName: "French (Switzerland)" },
];
const empty = { kept: { kind: "unanswered" } };

async function press(name) {
  assert.ok(nodes.has(ids.get(name)), name);
  await act(async () => send({ t: "press", id: ids.get(name) }));
}

async function open(t, settings, language = empty) {
  const draft = computerDraft();
  draft.keep({ page: "language", edits: {} });
  const fakes = [fake(useComputerSetup, () => ({
    account: { kind: "ready", create() {} }, reading: { language, keyboard: empty }, layouts,
    isSaving: false, save: () => assert.fail("changed a computer setting before Continue"),
  }))];
  t.after(async () => act(async () => { render(null); setLanguage("en"); }));
  await act(async () => {
    setLanguage("en");
    render(h(Fakes, { fakes }, h(Window, { title: "Test", onClose() {} },
      h(ComputerSetup, { draft, settings, suggestions: {}, isFrozen: true }))));
  });
  return draft;
}

test("the language menu closes in the chosen language and keeps the keyboard", async t => {
  const draft = await open(t, computer);
  const trigger = ids.get("setup-language");
  const title = [...nodes].find(([, props]) => props.text === "Language and keyboard")[0];
  await press("setup-layout");
  await press("setup-layout-list-ch:fr");
  for (const [value, language] of [
    ["de_DE", "de-DE"], ["ko_KR", "ko-KR"], ["zh_CN", "zh-CN"], ["pt_BR", "pt-BR"],
    ["es_ES", "es-ES"], ["fr_FR", "fr-FR"], ["it_IT", "it-IT"], ["en_US", "en"],
  ]) {
    const locale = value + ".UTF-8";
    await press("setup-language");
    assert.equal(nodes.get(trigger).expanded, true);
    await press("setup-language-list-" + locale);
    assert.equal(currentLanguage(), language);
    assert.equal(ids.get("setup-language"), trigger);
    assert.equal(nodes.get(trigger).expanded, false);
    assert.equal(nodes.get(trigger).label === "Language", language === "en");
    assert.equal(nodes.get(title).text === "Language and keyboard", language === "en");
    assert.deepEqual(draft.read().edits, { language: locale, keyboard });
  }
});

test("a saved regional choice changes the page and Welcome when going back", async t => {
  const saved = { kept: { kind: "answered", value: "de_CH.UTF-8" }, inForce: "de_CH.UTF-8" };
  await open(t, computer, saved);
  assert.equal(currentLanguage(), "de-CH");
  assert.equal(nodes.get(ids.get("setup-language")).label, "Sprache");
  await press("setup-back");
  assert.ok([...nodes.values()].some(node => node.text === "Willkommen bei Rouge"));
});

test("selecting a language in a canvas leaves the shared process alone", async t => {
  const draft = await open(t, undefined);
  await press("setup-language");
  await press("setup-language-list-ko_KR.UTF-8");
  assert.equal(draft.read().edits.language, "ko_KR.UTF-8");
  assert.equal(currentLanguage(), "en");
});
