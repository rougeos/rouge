import assert from "node:assert/strict";
import { test } from "node:test";
import { prepareDefaultAppsSearch } from "../src/defaultAppsSearch.ts";

const reader = Object.freeze({ id: "org.example.Reader", name: "Reader" });
const apps = Object.freeze([reader]);
const choice = { apps, defaultId: reader.id, defaultFrom: "person", reason: undefined };
const none = { apps: Object.freeze([]), defaultId: undefined, defaultFrom: undefined, reason: "noDefault" };
const pdf = { ...choice, fileKind: "application/pdf", group: "file", name: "Document PDF", extensions: ["pdf"] };
const jpeg = { ...none, reason: "savedAppUnavailable", fileKind: "image/jpeg", group: "file", name: "Image JPEG", extensions: ["jpg", "jpeg"] };
const text = { ...none, apps, reason: "choicesUnreadable", fileKind: "text/plain", group: "file", name: "Texte non formaté", extensions: ["txt"] };
const web = { ...none, fileKind: "x-scheme-handler/https", group: "web", name: undefined, extensions: [] };
const mail = { ...web, ...choice, fileKind: "x-scheme-handler/mailto", group: "mail", defaultFrom: "onlyApp" };
const rows = Object.freeze([web, mail, pdf, jpeg, text]);
for (const row of rows) {
  Object.freeze(row.extensions);
  Object.freeze(row);
}
const labelFor = group => group === "web" ? "Navigateur" : "Courrier";

test("one list supplies names, MIME types and dotless extensions without mutating choices", () => {
  const list = Proxy.revocable(rows, {});
  const labels = [];
  const search = prepareDefaultAppsSearch(list.proxy, "fr", group => {
    labels.push(group);
    return labelFor(group);
  });
  list.revoke();
  assert.deepEqual(search("  ").rows, rows);
  assert.equal(search(" .JpG ").rows[0], jpeg);
  assert.deepEqual(search(".image").rows, []);
  assert.deepEqual(search(".").rows, []);
  assert.deepEqual(search("TXT").rows, [text]);
  assert.deepEqual(search("APPLICATION/PDF").rows, [pdf]);
  assert.deepEqual(search("NON FORMATÉ").rows, [text]);
  assert.deepEqual(search("Non formate\u0301").rows, [text]);
  assert.deepEqual(search("formate").rows, []);
  assert.deepEqual(search("navigateur").rows, [web]);
  assert.deepEqual(search("COURRIER").rows, [mail]);
  assert.deepEqual(search("browser").rows, []);
  assert.deepEqual(search("Reader").rows, []);
  assert.equal(search("pdf", jpeg.fileKind).selected, jpeg);
  assert.deepEqual(labels, ["web", "mail"]);
});

test("the current list supplies selection even if hidden, renamed or reassigned", () => {
  const selected = prepareDefaultAppsSearch(rows, "fr", labelFor)("jpg", pdf.fileKind).selected;
  assert.equal(selected, pdf);
  const updated = { ...pdf, defaultFrom: "system", name: "Document signe\u0301" };
  const search = prepareDefaultAppsSearch([updated, text], "fr", labelFor);
  assert.equal(search("SIGNÉ", selected.fileKind).selected, updated);
  assert.deepEqual(search("SIGNÉ").rows, [updated]);
  assert.equal(search("", jpeg.fileKind).selected, undefined);
  assert.equal(search("", "APPLICATION/PDF").selected, undefined);
});

test("locale case applies to labels while MIME types and extensions remain stable", () => {
  const tiff = { ...pdf, fileKind: "image/tiff", name: "TIFF görüntüsü", extensions: ["tiff", "tif"] };
  const search = prepareDefaultAppsSearch([tiff, web, mail], "tr", group => group === "web" ? "Tarayıcı" : "Posta");
  assert.deepEqual(search("TARAYICI").rows, [web]);
  assert.deepEqual(search("IMAGE/TIFF").rows, [tiff]);
  assert.deepEqual(search(".TIF").rows, [tiff]);
  const english = prepareDefaultAppsSearch(rows, "en", group => group === "web" ? "Browser" : "Mail");
  assert.deepEqual(english("browser").rows, [web]);
  assert.deepEqual(english("mail").rows, [mail]);
});
