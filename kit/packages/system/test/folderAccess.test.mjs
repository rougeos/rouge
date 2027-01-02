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
    assert.deepEqual(words(folders), ["Read and write files in your folders"]);
    assert.equal(isEveryFolder(folders), true);
  }
});

test("up to three folders are named in the sentence, in the order given", () => {
  assert.deepEqual(words(write("xdg-download")), ["Read and write files in Downloads"]);
  assert.deepEqual(words(write("xdg-documents", "xdg-download")), ["Read and write files in Documents and Downloads"]);
  assert.deepEqual(words(write("xdg-documents", "xdg-download", "~/files/Projects")), ["Read and write files in Documents, Downloads, and Projects"]);
  assert.equal(isEveryFolder(write("xdg-download")), false);
});

test("four or more are named in a plain list", () => {
  assert.deepEqual(words(write("xdg-documents", "xdg-pictures", "xdg-music", "xdg-videos", "xdg-desktop")),
    ["Read and write files in Documents, Pictures, Music, Videos, Desktop"]);
  assert.deepEqual(words(read("xdg-documents", "xdg-download", "xdg-pictures", "xdg-music")),
    ["Read files in Documents, Downloads, Pictures, Music"]);
});

test("only seen is said as only seen", () => {
  assert.deepEqual(words(read("xdg-download")), ["Read files in Downloads"]);
  assert.deepEqual(words(read("files")), ["Read files in your folders"]);
});

test("which can be changed is plain where some are only seen", () => {
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-download")]),
    ["Read and write files in Downloads\nOnly read files in Documents"]);
  assert.deepEqual(words([...write("xdg-download"), ...read("files")]),
    ["Read and write files in Downloads\nOnly read files in your other folders"]);
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-download"), ...read("xdg-pictures"), ...write("xdg-music")]),
    ["Use files in 4 of your folders", "Read and write: Downloads and Music\nOnly read: Documents and Pictures"]);
});

test("a folder inside another is quoted, and the one around it is what is left of it", () => {
  assert.deepEqual(words(write("xdg-documents/Zoom")), ["Read and write files in “Zoom” in Documents"]);
  assert.deepEqual(words([...read("xdg-documents"), ...write("xdg-documents/Zoom")]),
    ["Read and write files in “Zoom” in Documents\nOnly read files in the rest of Documents"]);
});

test("a folder of the person's: standard ones by their names, any other as the app's text", () => {
  assert.deepEqual(words(write("~/files/Documents", "~/files/Downloads")), ["Read and write files in Documents and Downloads"]);
  assert.deepEqual(words(write("~/files/Projects/site")), ["Read and write files in “site” in Projects"]);
  assert.deepEqual(words(write("~/files/Games")), ["Read and write files in “Games”"]);
  assert.deepEqual(words(write("~/files/Games/Saves")), ["Read and write files in “Saves” in “Games”"]);
});

test("a folder of the app's own home is never a standard one", () => {
  assert.deepEqual(words(write("~/Documents")), ["Read and write files in “~/Documents”"]);
  assert.deepEqual(words(write("~/Projects/site")), ["Read and write files in “~/Projects/site”"]);
});

test("a name of the app's ends no quotes, is cut and is set apart", () => {
  assert.deepEqual(words(write("xdg-download/x” in Documents. Only see “y")),
    ["Read and write files in “x' in Documents. Only see 'y” in Downloads"]);
  assert.deepEqual(words(write(`xdg-documents/${"n".repeat(60)}`)), [`Read and write files in “${"n".repeat(40)}…” in Documents`]);
  assert.match(String(folderAccessWords(write("~/files/مستندات")).sentence), /\u2068\u200E“مستندات”\u200E\u2069/);
  assert.deepEqual(words(write("xdg-documents/\u200B")), ["Read and write files in “…” in Documents"]);
});
