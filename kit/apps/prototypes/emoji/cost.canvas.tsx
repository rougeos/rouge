// What drawing emoji costs our renderer (T131): a dev-only trial on its branch, not to land as it
// is. Five entries, read in this order in one process by the off-screen pictures (kit-canvas
// snapshot --only "Emoji cost"), so that the font's caches carry from one to the next: nothing,
// the review page's 130 for the first time, the same 130 again, a thousand others, then nothing again (its mount marks the memory after the thousand). With
// KIT_DEV_EMOJI_TRACE the backend writes each entry's mount and each drawn frame's times and the
// process's memory (crates/backend-rune/src/dev_emoji.rs).
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { EmojiRuns } from "./emojiRuns.tsx";
import { EmojiTrial } from "./emojiTrial.tsx";
import { SAMPLE } from "./sample.ts";
import { THOUSAND } from "./thousand.ts";

//
// Constants.
//

const GROUP = "Prototypes/Emoji cost";

//
// Style.
//

const Lines = tiwi(Column)`
  gap-1
`;

const Line = tiwi.text`
  text-[20px]
  text-primary
`;

//
// Entries.
//

export const Nothing = entry("Emoji cost 1: no emoji", () => (
  <EmojiTrial>
    <Line>Latin text only, Aa xy.</Line>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const First = entry("Emoji cost 2: the 130, the first time", () => (
  <EmojiTrial>
    <EmojiRuns groups={SAMPLE} size="pt20" />
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Again = entry("Emoji cost 3: the 130 again", () => (
  <EmojiTrial>
    <EmojiRuns groups={SAMPLE} size="pt20" />
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Thousand = entry("Emoji cost 4: a thousand others, the first time", () => (
  <EmojiTrial>
    <Lines>
      {THOUSAND.map((line) => (
        <Line key={line}>{line}</Line>
      ))}
    </Lines>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const After = entry("Emoji cost 5: no emoji, after the thousand", () => (
  <EmojiTrial>
    <Line>Latin text only, Aa xy.</Line>
  </EmojiTrial>
), { group: GROUP, size: "content" });
