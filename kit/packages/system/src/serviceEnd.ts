// How a call to one of our services ended when it was not done, in the words that our services share:
// `Refused` and `Unavailable` with a reason, and whether anything may have happened. Each client gives
// its interface's name and the reasons it knows. A reason that it does not know is `other`.
import type { ServiceResult } from "./serviceCall.ts";

export type CallFailure<Refused extends string, Unavailable extends string> =
  /** Not accepted: nothing was done. */
  | { readonly kind: "refused"; readonly reason: Refused | "notAllowed" | "other" }
  /** It cannot be done now: nothing was done. */
  | { readonly kind: "unavailable"; readonly reason: Unavailable | "noService" | "busy" | "notSent" | "other" }
  /** It may or may not have happened. Nothing is sent again. */
  | { readonly kind: "notKnown" };

/** The word for `word` of an interface, or `other`. */
export const wordOf = <T extends string>(words: Readonly<Record<string, T>>, word: unknown): T | "other" =>
  typeof word === "string" && Object.hasOwn(words, word) ? words[word]! : "other";

export function callFailureOf<Refused extends string, Unavailable extends string>(
  result: Exclude<ServiceResult<unknown>, { readonly kind: "done" }>, name: string,
  refused: Readonly<Record<string, Refused>>, unavailable: Readonly<Record<string, Unavailable>>,
): CallFailure<Refused, Unavailable> {
  switch (result.kind) {
    case "notSent":
      if (result.reason === "notAllowed") return { kind: "refused", reason: "notAllowed" };
      return { kind: "unavailable", reason: result.reason === "noService" || result.reason === "busy" ? result.reason : "notSent" };
    case "unknown":
      return { kind: "notKnown" };
    default: {
      const { error, parameters } = result;
      if (error === `${name}.Refused`) return { kind: "refused", reason: wordOf(refused, parameters.reason) };
      if (error === `${name}.Unavailable`) return { kind: "unavailable", reason: wordOf(unavailable, parameters.reason) };
      // Not a call it takes: nothing was done.
      if (error === `${name}.BadRequest` || error.startsWith("org.varlink.service.")) return { kind: "refused", reason: "other" };
      return { kind: "notKnown" };
    }
  }
}
