// The emoji the trial compares (T131): a dev-only trial on its branch, not to land as it is.
// The 130 of the review page, in its groups; then sequences (skin tones, mixed tones, families,
// professions, flags, keycaps), and the 19 emoji of Emoji 18.0 (2026-09-15).

export interface EmojiGroup {
  readonly name: string;
  readonly emoji: readonly string[];
}

export const SAMPLE: readonly EmojiGroup[] = [
  { name: "Faces", emoji: ["😀", "😂", "🙂", "🙃", "😉", "🥰", "🤔", "🤨", "🙄", "😏", "😬", "😮‍💨", "😔", "🥺", "😭", "😤", "🫠", "🫡", "🥹", "🙂‍↕️"] },
  { name: "Hands", emoji: ["👍", "👍🏻", "👍🏼", "👍🏽", "👍🏾", "👍🏿", "👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿", "🫶🏽", "🫱🏻‍🫲🏿"] },
  { name: "People", emoji: ["👩‍💻", "🧑🏾‍🚀", "👨‍🍳", "🧑‍⚕️", "👩🏻‍🔬", "🧑‍🦼‍➡️", "🏃‍♀️", "🏃🏿‍➡️", "🧑‍🦯", "🫅", "👨‍👩‍👧‍👦", "👩‍👩‍👦", "🧑‍🧑‍🧒", "👩🏽‍❤️‍👨🏿", "🧑🏻‍🤝‍🧑🏿", "💏🏼"] },
  { name: "Animals", emoji: ["🐶", "🐱", "🦊", "🐼", "🦉", "🐙", "🦋", "🦄", "🐈‍⬛", "🐦‍🔥", "🪿"] },
  { name: "Food", emoji: ["🍎", "🍕", "🌮", "🍣", "🍜", "🥑", "☕", "🍷", "🍋‍🟩", "🫛"] },
  { name: "Objects", emoji: ["💻", "📱", "🔑", "💡", "✏️", "🎁", "🧸", "🔒", "⚙️", "🪫", "🛟"] },
  { name: "Nature & travel", emoji: ["🚗", "✈️", "🚀", "🌋", "🌈", "☀️", "🌧️", "🔥"] },
  { name: "Symbols", emoji: ["❤️", "💔", "❤️‍🔥", "✅", "❌", "⚠️", "♻️", "➡️", "🆗", "💯", "🔴", "#️⃣", "1️⃣", "🈯"] },
  { name: "Flags", emoji: ["🇺🇸", "🇫🇷", "🇯🇵", "🇧🇷", "🇮🇳", "🇺🇦", "🇪🇺", "🇺🇳", "🏳️‍🌈", "🏳️‍⚧️", "🏴‍☠️", "🏴󠁧󠁢󠁳󠁣󠁴󠁿"] },
  { name: "Newest (16.0–18.0)", emoji: ["🫩", "🫆", "🇨🇶", "🫪", "🫈", "🫍", "🪊", "🪎", "🧑🏽‍🩰", "🫫", "🫹", "🫌", "🫝", "🛙"] },
];

export const SEQUENCES: readonly EmojiGroup[] = [
  { name: "Skin tones", emoji: ["👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿", "🧑", "🧑🏻", "🧑🏼", "🧑🏽", "🧑🏾", "🧑🏿"] },
  { name: "Mixed skin tones", emoji: ["🧑🏻‍🤝‍🧑🏿", "👩🏽‍❤️‍👨🏾", "👫🏼", "👩🏾‍🤝‍👨🏻", "🫱🏻‍🫲🏿"] },
  { name: "Families", emoji: ["👨‍👩‍👧‍👦", "👩‍👩‍👦", "👨‍👧", "🧑‍🧑‍🧒‍🧒", "👪", "🧑🏽‍🧑🏻‍🧒🏾"] },
  { name: "Professions", emoji: ["👩🏾‍💻", "🧑‍🚀", "👨🏻‍🚒", "👩‍⚕️", "🧑🏿‍🍳"] },
  { name: "Flags", emoji: ["🇺🇸", "🇫🇷", "🇯🇵", "🇧🇷", "🇮🇳", "🇰🇪", "🇺🇦", "🇺🇳", "🇪🇺", "🏴󠁧󠁢󠁥󠁮󠁧󠁿", "🏴󠁧󠁢󠁳󠁣󠁴󠁿", "🏴󠁧󠁢󠁷󠁬󠁳󠁿", "🏳️‍🌈", "🏴‍☠️", "🏁"] },
  { name: "Keycaps", emoji: ["0️⃣", "1️⃣", "2️⃣", "3️⃣", "4️⃣", "5️⃣", "6️⃣", "7️⃣", "8️⃣", "9️⃣", "#️⃣", "*️⃣", "🔟"] },
  { name: "Text or emoji presentation", emoji: ["❤", "❤️", "☺", "☺️", "™", "©️", "↔️", "👁️‍🗨️"] },
];

export const NEWEST: EmojiGroup = { name: "Emoji 18.0", emoji: ["🫫", "🫹", "🫹🏻", "🫹🏼", "🫹🏽", "🫹🏾", "🫹🏿", "🫺", "🫺🏻", "🫺🏼", "🫺🏽", "🫺🏾", "🫺🏿", "🫌", "🫝", "🛙", "🪋", "🪌", "🪍"] };

// The 18.0 emoji that are one code point, each followed by U+FE0F (emoji presentation).
export const NEWEST_VS16: EmojiGroup = { name: "18.0 with U+FE0F", emoji: ["🫫️", "🫹️", "🫺️", "🫌️", "🫝️", "🛙️", "🪋️", "🪌️", "🪍️"] };
