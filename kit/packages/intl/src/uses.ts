// The values and tags a message holds: what a translation may name, and what it may not. The
// tool's check and the run time both read them here.
import type { Message, Pattern } from "./messageFormat.ts";

//
// Types.
//

export interface Uses {
  readonly values: ReadonlySet<string>;
  /** Each tag, with the most times one variant has it. */
  readonly tags: ReadonlyMap<string, number>;
}

//
// Uses.
//

export function usesOfPattern(pattern: Pattern): Uses {
  const values = new Set<string>();
  const tags = new Map<string, number>();
  for (const part of pattern) {
    if (part.kind === "expression" && part.expression.arg?.kind === "variable") {
      values.add(part.expression.arg.name);
    } else if (part.kind === "markup" && part.markup !== "close") {
      tags.set(part.name, (tags.get(part.name) ?? 0) + 1);
    }
  }
  return { values, tags };
}

/** Of every variant, and the values that are chosen on. */
export function usesOf(message: Message): Uses {
  const patterns = message.kind === "pattern" ? [message.pattern] : message.variants.map((v) => v.pattern);
  const values = new Set<string>(message.kind === "select" ? message.selectors : []);
  const tags = new Map<string, number>();
  for (const uses of patterns.map(usesOfPattern)) {
    uses.values.forEach((v) => values.add(v));
    uses.tags.forEach((n, tag) => tags.set(tag, Math.max(n, tags.get(tag) ?? 0)));
  }
  return { values, tags };
}
