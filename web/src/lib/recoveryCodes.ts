// Recovery code parser for the D425 start-up failure and incomplete-installation screens.
// Pure and stateless: never logs or persists codes.

export const MAX_RECOVERY_CODE_LENGTH = 64;

export const START_FAILURE_LETTERS = ["A", "B", "C", "D"] as const;
export const RECOVERY_LETTERS = ["A", "B", "C", "D", "E"] as const;

export type StartFailureLetter = (typeof START_FAILURE_LETTERS)[number];
export type RecoveryLetter = (typeof RECOVERY_LETTERS)[number];
export type RecoveryScreen = "cannot-start" | "installation";

export type RecoveryDetail =
  | "all-tries-exhausted"
  | "emergency-mode"
  | "no-signin-screen"
  | "early-start-failed"
  | "incomplete-installation";

export type ParsedRecoveryCode =
  | {
      readonly kind: "empty";
    }
  | {
      readonly kind: "known";
      readonly letter: RecoveryLetter;
      readonly screen: RecoveryScreen;
      readonly detail: RecoveryDetail;
      readonly version: string | undefined;
      readonly normalizedCode: string;
      readonly rawCode: string;
    }
  | {
      readonly kind: "unknown";
      readonly rawCode: string;
      readonly isTruncated: boolean;
    };

// Exclude ASCII controls (C0 and DEL) and bidirectional formatting marks.
const CONTROL_AND_BIDI_PATTERN =
  /[^\u0020-\u007E\u0080-\uFFFF]|[\u200E\u200F\u202A-\u202E\u2066-\u2069]+/g;
const WHITESPACE_RUN_PATTERN = /\s+/g;
const RECOVERY_CODE_PATTERN =
  /^([A-Ea-e])(?:(?:-|\s)([0-9A-Za-z](?:[0-9A-Za-z._+-]{0,46}[0-9A-Za-z])?))?$/;

function sanitizeCodeText(input: string): string {
  return input
    .replace(CONTROL_AND_BIDI_PATTERN, "")
    .trim()
    .replace(WHITESPACE_RUN_PATTERN, " ");
}

function getRecoveryScreen(letter: RecoveryLetter): RecoveryScreen {
  if (letter === "E") {
    return "installation";
  }
  return "cannot-start";
}

function getRecoveryDetail(letter: RecoveryLetter): RecoveryDetail {
  switch (letter) {
    case "A":
      return "all-tries-exhausted";
    case "B":
      return "emergency-mode";
    case "C":
      return "no-signin-screen";
    case "D":
      return "early-start-failed";
    case "E":
      return "incomplete-installation";
  }
}

// Safely extract the `?code=` search parameter after TanStack Router's query parser,
// which may decode numeric or boolean-looking strings as numbers or booleans.
export function normalizeSearchCodeParam(value: unknown): string | undefined {
  const candidate = Array.isArray(value) ? value[0] : value;

  let raw: string | undefined;
  if (typeof candidate === "string") {
    raw = candidate;
  } else if (typeof candidate === "number" || typeof candidate === "boolean") {
    raw = String(candidate);
  }

  if (raw === undefined) {
    return undefined;
  }

  const cleaned = sanitizeCodeText(raw);
  if (cleaned.length === 0) {
    return undefined;
  }

  return cleaned;
}

export function parseRecoveryCode(
  input: string | undefined
): ParsedRecoveryCode {
  if (input === undefined) {
    return {kind: "empty"};
  }

  const cleaned = sanitizeCodeText(input);
  if (cleaned.length === 0) {
    return {kind: "empty"};
  }

  if (cleaned.length > MAX_RECOVERY_CODE_LENGTH) {
    return {
      kind: "unknown",
      rawCode: cleaned.slice(0, MAX_RECOVERY_CODE_LENGTH).trimEnd(),
      isTruncated: true,
    };
  }

  const match = RECOVERY_CODE_PATTERN.exec(cleaned);
  if (match === null) {
    return {
      kind: "unknown",
      rawCode: cleaned,
      isTruncated: false,
    };
  }

  const letter = match[1].toUpperCase() as RecoveryLetter;
  const version = match[2];

  if (version !== undefined && version.includes("..")) {
    return {
      kind: "unknown",
      rawCode: cleaned,
      isTruncated: false,
    };
  }

  return {
    kind: "known",
    letter,
    screen: getRecoveryScreen(letter),
    detail: getRecoveryDetail(letter),
    version,
    normalizedCode: version !== undefined ? `${letter}-${version}` : letter,
    rawCode: cleaned,
  };
}
