// When a press on something that came by itself counts: only once it has been in sight for a moment,
// so that a press or a key that was on its way as it came does nothing. The desktop's own questions and
// a `Dialog` that nobody asked for go by this one rule.
import type { InputBegan } from "@rouge-kit/react/platform";

/** How long something is in sight before a press counts, in ms. */
export const IN_SIGHT = 500;

/** Whether the press or the key that went down as `input` counts, where presses count from `from` on
 *  (`Date.now`'s clock). `from` is undefined while the thing is not on the screen. A held key that comes
 *  again never counts, nor does an input with no time. */
export function countsFrom(input: InputBegan | undefined, from: number | undefined): boolean {
  return from !== undefined && input !== undefined && !input.isRepeat && input.at >= from;
}
