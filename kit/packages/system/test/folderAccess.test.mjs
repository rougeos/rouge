// The words for an app's folders (T2882), in English as they are written.
import assert from "node:assert/strict";
import test from "node:test";
import { folderAccessWords, isEveryFolder } from "../src/folderAccess.ts";

const write = (...names) => names.map(name => ({ name, level: "write" }));
const read = (...names) => names.map(name => ({ name, level: "read" }));
const bare = text => String(text).replace(/[\u200E\u2068\u2069]/g, "");
const words = folders => {
  const { sentence, names } = folderAccessWords(folders);
  return names === undefined ? [bare(sentence)] : [bare(sentence), bare(names)];
};

test("with no folders said it reads as before them: all, to see and change", () => {
  for (const folders of [undefined, [], write("files")]) {
    assert.deepEqual(words(folders), ["See and change files in your folders"]);
    assert.equal(isEveryFolder(folders), true);
  }
});

test("up to three folders are named in the sentence, in the order given", () => {
  assert.deepEqual(words(write("xdg-download")), ["See and change files in Downloads"]);
  assert.deepEqual(words(write("xdg-documents", "xdg-download")), ["See and change files in Documents and Downloads"]);
  assert.deepEqual(words(write("xdg-documents", "xdg-download", "~/files/Projects")), ["See and change files in Documents, Downloads, and Projects"]);
  assert.equal(isEveryFolder(write("xdg-download")), false);
});

test("four or more are counted, and named under it", () => {
  assert.deepEqual(words(write("xdg-documents", "xdg-pictures", "xdg-music", "xdg-videos", "xdg-desktop")),
    ["See and change files in 5 of your folders", "Documents, Pictures, Music, Videos, and Desktop"]);
  assert.deepEqual(words(read("xdg-documents", "xdg-download", "xdg-pictures", "xdg-music")),
    ["See files in 4 of your folders", "Documents, Downloads, Pictures, and Music"]);
});

test("only seen is said as only seen", () => {
  assert.deepEqual(words(read("xdg-download")), ["See files in Downloads"]);
  assert.deepEqual(words(read("files")), ["See files in your folders"]);
});

test("which can be changed is plain where some are only seen", () => {
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-download")]),
    ["See and change files in Downloads\nOnly see files in Documents"]);
  assert.deepEqual(words([...write("xdg-download"), ...read("files")]),
    ["See and change files in Downloads\nOnly see files in your other folders"]);
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-download"), ...read("xdg-pictures"), ...write("xdg-music")]),
    ["Use files in 4 of your folders", "See and change: Downloads and Music\nOnly see: Documents and Pictures"]);
});

test("a folder inside another is quoted, and the one around it is what is left of it", () => {
  assert.deepEqual(words(write("xdg-documents/Zoom")), ["See and change files in “Zoom” in Documents"]);
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-documents/Zoom")]),
    ["See and change files in “Zoom” in Documents\nOnly see files in the rest of Documents"]);
});

test("a folder of the person's: standard ones by their names, any other as the app's text", () => {
  assert.deepEqual(words(write("~/files/Documents", "~/files/Downloads")), ["See and change files in Documents and Downloads"]);
  assert.deepEqual(words(write("~/files/Projects/site")), ["See and change files in “site” in Projects"]);
  assert.deepEqual(words(write("~/files/Games")), ["See and change files in “Games”"]);
  assert.deepEqual(words(write("~/files/Games/Saves")), ["See and change files in “Saves” in “Games”"]);
});

test("a folder of the app's own home is never a standard one", () => {
  assert.deepEqual(words(write("~/Documents")), ["See and change files in “~/Documents”"]);
  assert.deepEqual(words(write("~/Projects/site")), ["See and change files in “~/Projects/site”"]);
});

test("a name of the app's ends no quotes, is cut and is set apart", () => {
  assert.deepEqual(words(write("xdg-download/x” in Documents. Only see “y")),
    ["See and change files in “x' in Documents. Only see 'y” in Downloads"]);
  assert.deepEqual(words(write(`xdg-documents/${"n".repeat(60)}`)), [`See and change files in “${"n".repeat(40)}…” in Documents`]);
  assert.match(String(folderAccessWords(write("~/files/مستندات")).sentence), /\u2068\u200E“مستندات”\u200E\u2069/);
  assert.deepEqual(words(write("xdg-documents/\u200B")), ["See and change files in “…” in Documents"]);
});
