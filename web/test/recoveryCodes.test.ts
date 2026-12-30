import assert from "node:assert/strict";
import {test} from "vite-plus/test";
import {
  MAX_RECOVERY_CODE_LENGTH,
  normalizeSearchCodeParam,
  parseRecoveryCode,
} from "../src/lib/recoveryCodes";

test("parseRecoveryCode returns empty for missing or blank input", () => {
  assert.deepEqual(parseRecoveryCode(undefined), {kind: "empty"});
  assert.deepEqual(parseRecoveryCode(""), {kind: "empty"});
  assert.deepEqual(parseRecoveryCode("   \t\n  "), {kind: "empty"});
  assert.deepEqual(parseRecoveryCode("\u0000\u001F\u202E"), {kind: "empty"});
});

test("parseRecoveryCode parses single-letter codes A through E case-insensitively", () => {
  const cases = [
    {
      input: "A",
      letter: "A",
      screen: "cannot-start",
      detail: "all-tries-exhausted",
    },
    {
      input: "a",
      letter: "A",
      screen: "cannot-start",
      detail: "all-tries-exhausted",
    },
    {input: "B", letter: "B", screen: "cannot-start", detail: "emergency-mode"},
    {
      input: "c",
      letter: "C",
      screen: "cannot-start",
      detail: "no-signin-screen",
    },
    {
      input: " D ",
      letter: "D",
      screen: "cannot-start",
      detail: "early-start-failed",
    },
    {
      input: "E",
      letter: "E",
      screen: "installation",
      detail: "incomplete-installation",
    },
    {
      input: "e",
      letter: "E",
      screen: "installation",
      detail: "incomplete-installation",
    },
  ] as const;

  for (const item of cases) {
    const parsed = parseRecoveryCode(item.input);
    assert.equal(parsed.kind, "known");
    assert.equal(parsed.letter, item.letter);
    assert.equal(parsed.screen, item.screen);
    assert.equal(parsed.detail, item.detail);
    assert.equal(parsed.version, undefined);
    assert.equal(parsed.normalizedCode, item.letter);
  }
});

test("parseRecoveryCode parses letter + hyphen or space + version string", () => {
  const withHyphen = parseRecoveryCode("A-1.20261224.2900");
  assert.deepEqual(withHyphen, {
    kind: "known",
    letter: "A",
    screen: "cannot-start",
    detail: "all-tries-exhausted",
    version: "1.20261224.2900",
    normalizedCode: "A-1.20261224.2900",
    rawCode: "A-1.20261224.2900",
  });

  const withSpace = parseRecoveryCode("c   1.20261224.2900");
  assert.deepEqual(withSpace, {
    kind: "known",
    letter: "C",
    screen: "cannot-start",
    detail: "no-signin-screen",
    version: "1.20261224.2900",
    normalizedCode: "C-1.20261224.2900",
    rawCode: "c 1.20261224.2900",
  });

  const withSuffix = parseRecoveryCode("b-1.20261224.2900-rc1");
  assert.equal(withSuffix.kind, "known");
  assert.equal(withSuffix.letter, "B");
  assert.equal(withSuffix.detail, "emergency-mode");
  assert.equal(withSuffix.version, "1.20261224.2900-rc1");
  assert.equal(withSuffix.normalizedCode, "B-1.20261224.2900-rc1");

  const installationWithVersion = parseRecoveryCode("E-1.20261224.2900");
  assert.equal(installationWithVersion.kind, "known");
  assert.equal(installationWithVersion.screen, "installation");
  assert.equal(installationWithVersion.detail, "incomplete-installation");
  assert.equal(installationWithVersion.version, "1.20261224.2900");
});

test("parseRecoveryCode rejects unknown letters and invalid version formats", () => {
  const invalidInputs = [
    "Z-999",
    "F",
    "A-",
    "A--1.20261224.2900",
    "A-1.20261224.",
    "A-1..2",
    "A-1 2",
    "123",
    "A-<script>alert(1)</script>",
    "A-../etc/passwd",
  ];

  for (const input of invalidInputs) {
    const parsed = parseRecoveryCode(input);
    assert.equal(parsed.kind, "unknown", `Expected "${input}" to be unknown`);
    assert.equal(parsed.isTruncated, false);
    assert.equal(parsed.rawCode, input);
  }
});

test("parseRecoveryCode strips control and bidi characters and caps length", () => {
  const withControlChars = parseRecoveryCode("\u0007A-1.20261224.2900\u202E");
  assert.equal(withControlChars.kind, "known");
  assert.equal(withControlChars.normalizedCode, "A-1.20261224.2900");

  const tooLong = `A-${"1".repeat(MAX_RECOVERY_CODE_LENGTH + 10)}`;
  const parsedLong = parseRecoveryCode(tooLong);
  assert.equal(parsedLong.kind, "unknown");
  assert.equal(parsedLong.isTruncated, true);
  assert.equal(parsedLong.rawCode.length, MAX_RECOVERY_CODE_LENGTH);
});

test("normalizeSearchCodeParam handles TanStack Router decoded scalar search params", () => {
  assert.equal(normalizeSearchCodeParam(undefined), undefined);
  assert.equal(normalizeSearchCodeParam(""), undefined);
  assert.equal(normalizeSearchCodeParam("   "), undefined);
  assert.equal(
    normalizeSearchCodeParam("A-1.20261224.2900"),
    "A-1.20261224.2900"
  );
  assert.equal(normalizeSearchCodeParam(123), "123");
  assert.equal(normalizeSearchCodeParam(true), "true");
  assert.equal(normalizeSearchCodeParam(["B-1.2", "C-1.3"]), "B-1.2");
  assert.equal(normalizeSearchCodeParam({nested: "A"}), undefined);
});
