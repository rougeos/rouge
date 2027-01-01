// Eight monospace fonts in the places the system uses one, for the owner to pick (T2870). Preview only:
// `style={{ face }}` names the family of the monospace text below it, a change of this branch alone.
// The second pair of entries picks what draws the characters Commit Mono lacks: a face is then a
// list of families, Commit Mono first. The first pair of entries puts Commit Mono beside Open
// Mono (T3022), each with its fallbacks.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { tokenize, drawnRuns, type SyntaxLanguage } from "./syntax.ts";
import { TerminalView } from "./terminalView.tsx";
import { useTerminal } from "./useTerminal.ts";

//
// Types.
//

interface Font {
  readonly value: string;
  readonly label: string;
  /** The family's name as its file declares it. */
  readonly face: string;
}

type Appearance = "light" | "dark";
type Points = 11 | 12 | 13 | 14;

//
// Constants.
//

const FONTS: Font[] = [
  { value: "fira", label: "Fira Code", face: "Fira Code" },
  { value: "jetbrains", label: "JetBrains Mono", face: "JetBrains Mono" },
  { value: "geist", label: "Geist Mono", face: "Geist Mono" },
  { value: "plex", label: "IBM Plex Mono", face: "IBM Plex Mono Var" },
  { value: "commit", label: "Commit Mono", face: "CommitMonoV143" },
  { value: "monaspace", label: "Monaspace Neon", face: "Monaspace Neon Var" },
  { value: "noto", label: "Noto Sans Mono", face: "Noto Sans Mono" },
  { value: "open", label: "Open Mono", face: "OpenMono" },
];

/** Behind each candidate, DejaVu Sans Mono: what the image has for a character that neither Commit
 *  Mono nor the candidate has (it is on the image whatever is picked). */
const behind = (family: string) => `CommitMonoV143, ${family}${family === "DejaVu Sans Mono" ? "" : ", DejaVu Sans Mono"}`;

interface Paired extends Font {
  /** Measured from the files (T3022). */
  readonly facts: string;
  readonly note: string;
}

/** The two being compared, each with the fonts that draw what it lacks. */
const PAIR: Paired[] = [
  { value: "commit", label: "Commit Mono", face: behind("Noto Sans Mono"), facts: "1,175 characters, no Cyrillic (Noto draws it) · small letters 99% of Inter's, capitals 96% · italic is the upright, slanted · one file, 281 KB", note: "This chain has no ⎿ ⏺ ⏵ ⏸ ✨ ⧉ ☰: here macOS draws them." },
  { value: "open", label: "Open Mono", face: "OpenMono, Noto Sans Mono, DejaVu Sans Mono", facts: "3,527 characters, Cyrillic included · small letters 95% of Inter's, capitals 95% · italic has its own a, b, e, g · eight files, 10.1 MB", note: "✓ ✔ ✗ ✘ ✕ ★ here are DejaVu's. This chain has no braille (⠋ ⣾) and no ✨ ⧉ ⎇: here macOS draws them." },
];

interface Fallback extends Font {
  /** Measured from the files (T2870). */
  readonly facts: string;
}

const FALLBACKS: Fallback[] = [
  { value: "noto", label: "Noto Sans Mono", face: behind("Noto Sans Mono"), facts: "Image's 2.014 · 0.600 em · all Cyrillic, polytonic, Vietnamese · no ❯ ✘ (DejaVu draws them) · bold, no italic · on the image, moves with the base · normal line at 13 px: 15 → 18" },
  { value: "jetbrains", label: "JetBrains Mono", face: behind("JetBrains Mono"), facts: "2.304 · 0.600 em · RU UK BG SR, Vietnamese · 122/304 Cyrillic, no polytonic · ❯, no ✘ · bold, italic · not on the image · normal line: 15 → 17 or 18" },
  { value: "fira", label: "Fira Code", face: behind("Fira Code"), facts: "6.2 · 0.615 em, wider · 288/304 Cyrillic, polytonic · no Vietnamese, no ❯ ✘ · bold, no italic · TEST image only · normal line: 15 → 16" },
  { value: "plex", label: "IBM Plex Mono", face: behind("IBM Plex Mono Var"), facts: "1.000 · 0.600 em · RU UK BG SR, Vietnamese · 194/304 Cyrillic, no polytonic · no ❯ ✘ · bold, italic · not on the image · normal line: 15 → 17 or 18" },
  { value: "dejavu", label: "DejaVu Sans Mono", face: behind("DejaVu Sans Mono"), facts: "2.37 · 0.602 em · RU UK BG SR, polytonic · 186/304 Cyrillic, half of Vietnamese · ❯ ✘ · bold, italic (slanted) · on the image, moves with the base · normal line: 15 → 15 to 17" },
];

/** What no candidate has: the image draws them from another of its fonts, this window from macOS's. */
const NOBODY = "No candidate has ⏺ ⎿: here macOS draws them; the image uses one of its own fonts. ⚡ is drawn by the emoji font. Powerline and braille signs are Commit Mono's own (Noto and DejaVu have neither). A normal line grows in web, GTK and Qt, not in our apps, which set line heights.";

const MIXED = "Съешь ещё булок ❯ ✘ Ґє ἄνθρωπος Tiếng Việt";

/** Characters that one of the two has and the other lacks, or that the two draw differently. */
const DIFFERS = ["✓ ✔ ✗ ✘ ✕ ❯ ❮ ➜ ⌘ ⌥ ⚡ ★ ⎇", "⠋⠙⠹⠸⠼⠴ ⣾⣽⣻ ∀ ∂ ∈ ∑ ⊂ ⏎ ⌫ ⟨⟩", "Привет Ґєї Tiếng Việt ƒ ə ﬁ", "abefg 0O 1lI| 6 9 @ & % { } ~ * $"];

/** This branch is older than the terminal's own lines (T2933). */
const PAIR_NOTE = "This preview's terminal takes table lines from the font; the system's Terminal now draws them itself.";

const PAIR_SCRIPT = [
  "s fg=4", "p ~/проекты/kit", "s", "p  on main ", "s bold fg=5", "p ❯ ", "s", "p cargo test", "n",
  "p ⠋ ⠙ ⠹ building  ⣾ ⣽ ⣻", "n",
  "s fg=2", "p ✓ ✔ ", "s", "p parses empty input", "n",
  "s fg=1", "p ✗ ✘ ", "s", "p keeps order: 3 != 2 -> retry => <= >= === ~=", "n",
  "p ⏺ Read(src/paint.rs)  ➜ ⚡ ⚠ ★ ⎇ ⌘", "n",
  "s italic", "p italic: a b e f g k Привет 0123", "s", "n",
  "s bold italic", "p bold italic: a b e f g k 0123", "s", "n",
  "s bold", "p bold: Съешь ещё булок ❯ ✘ Έψιλον", "s", "n",
  "p 0O 1lI| 5S 8B {}[]() != -> =>", "n",
  "p ┌──────────┬────────┐", "n",
  "p │ paint.rs │  1,084 │", "n",
  "p └──────────┴────────┘ ▁▄█ ░▒▓", "n",
  "s bold fg=2", "p dev@rouge", "s", "p $ ",
].join("\n");

const APPEARANCES: readonly Appearance[] = ["light", "dark"];

const CHARACTERS = "0O 1lI| 5S 8B {}[]() -> != => :: === <= ~^@#$%&*";

/** The stand-in terminal's own script (kit_core::terminal::stand_in): `p` prints, `n` ends a line,
 *  `s` sets the style. */
const SCRIPT = [
  "s bold fg=2", "p dev@rouge", "s", "p :", "s fg=4", "p ~/kit", "s", "p $ git status", "n",
  "p On branch kit/mono", "n",
  "s fg=2", "p   new file:  fonts/Mono-VF.ttf", "s", "n",
  "s fg=1", "p   modified:  src/paint.rs", "s", "n",
  "s bold fg=1", "p error[E0308]", "s bold", "p : mismatched types", "s", "n",
  "s fg=4", "p   --> ", "s", "p src/main.rs:14:9", "n",
  "p 14 | let n: u32 = \"0O1lI\";  // != -> =>", "n",
  "p ┌──────────┬────────┬─────────┐", "n",
  "p │ file     │  lines │  ms     │", "n",
  "p ├──────────┼────────┼─────────┤", "n",
  "p │ paint.rs │  1,084 │  36.57  │", "n",
  "p └──────────┴────────┴─────────┘ ▁▄█ ✓ → ●", "n",
  "s bold fg=2", "p dev@rouge", "s", "p :", "s fg=4", "p ~/kit", "s", "p $ ",
].join("\n");

const RUST = `fn fit(size: f32, n: &[u8]) -> Option<(f32, u16)> {
    let px = (size * 2.0).round().max(1.0);
    match n.len() {
        0 | 1 => None, // 0O1lI: != <= >= && ||
        _ if px != 26.0 => Some((px / 2.0, 0xFF_u16)),
        _ => Some((13.5e-1, 1_024 ^ 0b1010)),
    }
}`;

const TYPESCRIPT = `export const sum = <T,>(xs: readonly T[]) => {
  const re = /^[0-9a-f]{8}$/i;
  return xs.reduce((a, x) => a + (x?.n ?? 0), 0);
};
if (a !== b && c >= 10) log(\`\${a}::\${b} -> \${c}\`);
type Id = { [key: string]: number | null };`;

/** The card's code is shorter than the page's, so that the cards fit side by side. */
const SHORT = `fn fit(n: &[u8]) -> Option<(f32, u16)> {
    let px = (13.5 * 2.0).round().max(1.0);
    match n.len() { // 0O1lI
        0 | 1 => None,
        _ => Some((px != 26.0, 0xFF ^ 0b10)),
    }
}`;

/** Latin and other letters on the same lines, as a shell and an agent print them. */
const MIXED_SCRIPT = [
  "s fg=4", "p ~/проекты/kit", "s", "p  on main ", "s bold fg=5", "p ❯ ", "s", "p cargo test", "n",
  "s fg=2", "p ✔ ", "s", "p разбирает пустой ввод", "n",
  "s fg=1", "p ✘ ", "s", "p держит порядок: ожидалось 3, получено 2", "n",
  "p ⏺ Read(src/paint.rs)", "n",
  "p   ⎿  36 строк  ✻ Thinking…  ⚡", "n",
  "s bold fg=2", "p dev@rouge", "s", "p $ git log -2", "n",
  "s fg=3", "p commit 9f3c1ab (HEAD -> main)", "s", "n",
  "p Author: Дмитрий Ёлкин <d@example.org>", "n",
  "p     Исправить порядок файлов в «Загрузках»", "n",
  "s fg=3", "p commit 41be0d2", "s", "n",
  "p Author: Олена Ґудзь <o@example.org>", "n",
  "p     Виправити пошук: є, ї, ґ", "n",
  "s bold fg=2", "p dev@rouge", "s", "p $ ls", "n",
  "s fg=4", "p Документы   Ελληνικά    Фото        ", "s", "p src", "n",
  "s fg=4", "p Загрузки    Μουσική     Музика      ", "s", "p Tiếng.txt", "n",
  "p Отчёт.odt   αρχείο.txt  Ђорђе.pdf   README.md", "n",
  "p ┌───────────┬───────┭───────┐", "n",
  "p │ файл      │ строк │  мс   │", "n",
  "p │ paint.rs  │ 1 084 │ 36.57 │", "n",
  "p └───────────┴───────┴───────┘", "n",
  "s bold", "p Жирный: Съешь ещё булок ❯ ✘ Έψιλον", "s", "n",
  "s bold fg=5", "p ❯ ", "s",
].join("\n");

const MIXED_RUST = `// Привет! Ёж, щука и ещё немного: «ё», Ї, Ђ, Љ
let greeting = "Здравствуйте, мир!";
// Δx = √(α² + β²) · Σλᵢ ≤ π/2 — ἄνθρωπος ❯ ✘
fn площадь(r: f64) -> f64 { 3.14 * r * r }`;

const MIXED_TYPESCRIPT = `const labels = { save: "Зберегти", no: "Отказ" };
// Српски: Ђ Љ Њ Ћ Џ · Български: щъркел
const hello = "Tiếng Việt: đường, phở, ngữ";
if (n !== 0) log(\`✔ \${labels.save} → \${n}\`);`;

//
// Props.
//

interface InlineProps {
  readonly points: Points;
}

interface SessionProps {
  readonly points: Points;
}

interface CodeProps {
  readonly code: string;
  readonly language: SyntaxLanguage;
  readonly points: Points;
}

interface FallbackProps {
  readonly appearance: Appearance;
  readonly font: Fallback;
}

interface MixedProps {
  readonly points: Points;
}

interface PairProps {
  readonly appearance: Appearance;
  readonly font: Paired;
}

interface PairSessionProps {
  readonly points: Points;
}

interface SheetProps {
  readonly appearance: Appearance;
  readonly font: Font;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
  p-6
`;

const Sheets = tiwi(Row)`
  gap-5
  items-start
`;

const Sheet = tiwi(Column)`
  gap-4
  w-[500px]
  p-5
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-2
`;

const Grid = tiwi(Column)`
  gap-5
`;

const Card = tiwi(Column)`
  gap-3
  w-[430px]
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-2
`;

const Name = tiwi.text`
  h-[20px]
  text-sm
  leading-[20px]
  font-semibold
  text-primary
`;

const Heading = tiwi.text`
  text-xs
  text-secondary
`;

const Characters = tiwi.text`
  h-[19px]
  font-mono
  text-[13px]
  leading-[19px]
  text-primary
`;

const Weights = tiwi(Row)`
  gap-3
  items-baseline
  h-[19px]
`;

const Weight = tiwi.text`
  font-mono
  text-[13px]
  leading-[19px]
  text-primary

  ${{
    weight: {
      regular: "font-normal",
      medium: "font-medium",
      semibold: "font-semibold",
      bold: "font-bold",
    },
  }}
`;

const Screen = tiwi.view`
  overflow-hidden
  rounded-lg
  corner-continuous
  border-hairline
  border-line-1

  ${{
    size: {
      "11": "h-[212px]",
      "12": "h-[232px]",
    },
  }}
`;

const Well = tiwi(Column)`
  px-3
  py-2
  rounded-lg
  corner-continuous
  bg-surface-3
  overflow-hidden
`;

const CodeLine = tiwi.text`
  font-mono
  text-primary

  ${{
    size: {
      "12": `
        h-[17px]
        text-[12px]
        leading-[17px]
      `,
      "13": `
        h-[19px]
        text-[13px]
        leading-[19px]
      `,
    },
  }}
`;

const Token = tiwi.text`
  ${{
    kind: {
      plain: "text-primary",
      keyword: "text-syntax-keyword",
      string: "text-syntax-string",
      number: "text-syntax-number",
      comment: "text-syntax-comment",
      type: "text-syntax-type",
      function: "text-syntax-function",
      tag: "text-syntax-tag",
      attribute: "text-syntax-attribute",
      punctuation: "text-syntax-punctuation",
    },
  }}
`;

const Sentence = tiwi.text`
  text-primary

  ${{
    size: {
      "11": `
        h-[16px]
        text-[11px]
        leading-[16px]
      `,
      "13": `
        h-[19px]
        text-[13px]
        leading-[19px]
      `,
      "14": `
        h-[21px]
        text-[14px]
        leading-[21px]
      `,
    },
  }}
`;

const Mono = tiwi.text`
  font-mono
`;

const Mixed = tiwi.text`
  h-[19px]
  font-mono
  text-[13px]
  leading-[19px]
  text-primary

  ${{
    weight: {
      regular: "font-normal",
      bold: "font-bold",
    },
  }}
`;

const MixedSheet = tiwi(Column)`
  gap-3
  w-[470px]
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-2
`;

const Facts = tiwi.text`
  h-[45px]
  whitespace-normal
  text-[11px]
  leading-[15px]
  text-secondary
`;

const Note = tiwi.text`
  whitespace-normal
  text-xs
  text-secondary
`;

const MixedScreen = tiwi.view`
  overflow-hidden
  rounded-lg
  corner-continuous
  border-hairline
  border-line-1

  ${{
    size: {
      "11": "h-[340px]",
      "12": "h-[364px]",
    },
  }}
`;

const PairSheet = tiwi(Column)`
  gap-3
  w-[540px]
  p-5
  rounded-xl
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-2
`;

const Italic = tiwi.text`
  h-[19px]
  font-mono
  text-[13px]
  leading-[19px]
  italic
  text-primary

  ${{
    weight: {
      regular: "font-normal",
      bold: "font-bold",
    },
  }}
`;

const PairScreen = tiwi.view`
  overflow-hidden
  rounded-lg
  corner-continuous
  border-hairline
  border-line-1

  ${{
    size: {
      "11": "h-[240px]",
      "12": "h-[256px]",
      "13": "h-[278px]",
      "14": "h-[300px]",
    },
  }}
`;

//
// Component.
//

const Session: FC<SessionProps> = props => {
  const { points } = props;
  const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });

  useEffect(() => {
    terminal.setSize({ columns: 48, rows: 14 });
    void terminal.write(new TextEncoder().encode(SCRIPT));
    terminal.goLive();
  }, [terminal]);

  return (
    <Screen $size={`${points}` as "11" | "12"}>
      <TerminalView terminal={terminal} label={`Terminal, ${points} pt`} textSize={points} onResize={async () => "written"} onInputRefused={() => {}} onOpenLink={() => {}} />
    </Screen>
  );
};

const Code: FC<CodeProps> = props => {
  const { code, language, points } = props;

  return (
    <Well role="none">
      {tokenize(code, language).map((line, i) => (
        <CodeLine key={i} $size={`${points}` as "12" | "13"}>
          {drawnRuns(line).map((token, j) => <Token key={j} $kind={token.kind}>{token.text}</Token>)}
        </CodeLine>
      ))}
    </Well>
  );
};

const Inline: FC<InlineProps> = props => {
  const { points } = props;
  const size = `${points}` as "11" | "13" | "14";

  return (
    <Column role="none">
      <Sentence $size={size}>Run <Mono>git status</Mono>, then open <Mono>~/.config/rouge</Mono> ({points} pt).</Sentence>
      <Sentence $size={size}>Build 1284 took <Mono>36.5 s</Mono>; set <Mono>retries = 0</Mono> in <Mono>Il1.toml</Mono>.</Sentence>
    </Column>
  );
};

const Weighted: FC = () => (
  <Weights role="none">
    <Weight $weight="regular">Regular 0123</Weight>
    <Weight $weight="medium">Medium 0123</Weight>
    <Weight $weight="semibold">Semibold 0123</Weight>
    <Weight $weight="bold">Bold 0123</Weight>
  </Weights>
);

const Specimen: FC<SheetProps> = props => {
  const { appearance, font } = props;

  return (
    <Sheet appearance={appearance} style={{ face: font.face }} role="none">
      <Name>{font.label}</Name>
      <Characters>{CHARACTERS}</Characters>
      <Weighted />
      <Heading>Terminal, 11 pt and 12 pt</Heading>
      <Session points={11} />
      <Session points={12} />
      <Heading>Inside a sentence, 11, 13 and 14 pt</Heading>
      <Inline points={11} />
      <Inline points={13} />
      <Inline points={14} />
      <Heading>Rust and TypeScript, 13 pt</Heading>
      <Code code={RUST} language="rust" points={13} />
      <Code code={TYPESCRIPT} language="tsx" points={13} />
      <Heading>Rust and TypeScript, 12 pt</Heading>
      <Code code={RUST} language="rust" points={12} />
      <Code code={TYPESCRIPT} language="tsx" points={12} />
    </Sheet>
  );
};

const Compared: FC<SheetProps> = props => {
  const { appearance, font } = props;

  return (
    <Card appearance={appearance} style={{ face: font.face }} role="none">
      <Name>{font.label}</Name>
      <Characters>0O 1lI| 5S 8B {"{}[]"}() -&gt; != =&gt; :: ===</Characters>
      <Weighted />
      <Session points={12} />
      <Code code={SHORT} language="rust" points={12} />
      <Inline points={13} />
    </Card>
  );
};

const Switched: FC = () => {
  const [value, setValue] = useState("fira");
  const font = FONTS.find(f => f.value === value)!;

  return (
    <Page role="none">
      <SegmentedControl label="Font" options={FONTS} value={value} onChange={setValue} testID="mono-font" />
      <Sheets role="none">
        {APPEARANCES.map(appearance => <Specimen key={appearance} appearance={appearance} font={font} />)}
      </Sheets>
    </Page>
  );
};

const SideBySide: FC = () => (
  <Page role="none">
    {APPEARANCES.map(appearance => (
      <Grid key={appearance} role="none">
        {[0, 4].map(from => (
          <Sheets key={from} role="none">
            {FONTS.slice(from, from + 4).map(font => <Compared key={font.value} appearance={appearance} font={font} />)}
          </Sheets>
        ))}
      </Grid>
    ))}
  </Page>
);

const MixedSession: FC<MixedProps> = props => {
  const { points } = props;
  const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });

  useEffect(() => {
    terminal.setSize({ columns: 56, rows: 22 });
    void terminal.write(new TextEncoder().encode(MIXED_SCRIPT));
    terminal.goLive();
  }, [terminal]);

  return (
    <MixedScreen $size={`${points}` as "11" | "12"}>
      <TerminalView terminal={terminal} label={`Terminal, ${points} pt`} textSize={points} onResize={async () => "written"} onInputRefused={() => {}} onOpenLink={() => {}} />
    </MixedScreen>
  );
};

const Candidate: FC<FallbackProps> = props => {
  const { appearance, font } = props;

  return (
    <MixedSheet appearance={appearance} style={{ face: font.face }} role="none">
      <Name>{`Commit Mono + ${font.label}`}</Name>
      <Facts>{font.facts}</Facts>
      <Mixed $weight="regular">{MIXED}</Mixed>
      <Mixed $weight="bold">{MIXED}</Mixed>
      <Heading>Terminal, 11 pt</Heading>
      <MixedSession points={11} />
      <Heading>Terminal, 12 pt</Heading>
      <MixedSession points={12} />
      <Heading>Code, 12 pt</Heading>
      <Code code={MIXED_RUST} language="rust" points={12} />
      <Code code={MIXED_TYPESCRIPT} language="tsx" points={12} />
      <Heading>Code, 13 pt</Heading>
      <Code code={MIXED_RUST} language="rust" points={13} />
      <Code code={MIXED_TYPESCRIPT} language="tsx" points={13} />
      <Note>{NOBODY}</Note>
    </MixedSheet>
  );
};

const FallbackSwitched: FC = () => {
  const [value, setValue] = useState("noto");
  const font = FALLBACKS.find(f => f.value === value)!;

  return (
    <Page role="none">
      <SegmentedControl label="Fallback font" options={FALLBACKS} value={value} onChange={setValue} testID="mono-fallback" />
      <Sheets role="none">
        {APPEARANCES.map(appearance => <Candidate key={appearance} appearance={appearance} font={font} />)}
      </Sheets>
    </Page>
  );
};

const FallbackSideBySide: FC = () => (
  <Page role="none">
    {APPEARANCES.map(appearance => (
      <Sheets key={appearance} role="none">
        {FALLBACKS.map(font => <Candidate key={font.value} appearance={appearance} font={font} />)}
      </Sheets>
    ))}
  </Page>
);

//
// Entries.
//

const PairSession: FC<PairSessionProps> = props => {
  const { points } = props;
  const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });

  useEffect(() => {
    terminal.setSize({ columns: 50, rows: 15 });
    void terminal.write(new TextEncoder().encode(PAIR_SCRIPT));
    terminal.goLive();
  }, [terminal]);

  return (
    <PairScreen $size={`${points}` as "11" | "12" | "13" | "14"}>
      <TerminalView terminal={terminal} label={`Terminal, ${points} pt`} textSize={points} onResize={async () => "written"} onInputRefused={() => {}} onOpenLink={() => {}} />
    </PairScreen>
  );
};

const Pair: FC<PairProps> = props => {
  const { appearance, font } = props;

  return (
    <PairSheet appearance={appearance} style={{ face: font.face }} role="none">
      <Name>{font.label}</Name>
      <Facts>{font.facts}</Facts>
      <Heading>Where they differ</Heading>
      {DIFFERS.map(line => <Mixed key={line} $weight="regular">{line}</Mixed>)}
      <Italic $weight="regular">Italic: a b e f g k 0123 Привет</Italic>
      <Italic $weight="bold">Bold italic: a b e f g k 0123</Italic>
      <Weighted />
      <Heading>Terminal, 11 pt</Heading>
      <PairSession points={11} />
      <Heading>Terminal, 12 pt</Heading>
      <PairSession points={12} />
      <Heading>Terminal, 13 pt</Heading>
      <PairSession points={13} />
      <Heading>Terminal, 14 pt</Heading>
      <PairSession points={14} />
      <Heading>Inside a sentence, 11, 13 and 14 pt</Heading>
      <Inline points={11} />
      <Inline points={13} />
      <Inline points={14} />
      <Heading>Rust and TypeScript, 12 pt</Heading>
      <Code code={RUST} language="rust" points={12} />
      <Code code={TYPESCRIPT} language="tsx" points={12} />
      <Heading>Rust and TypeScript, 13 pt</Heading>
      <Code code={RUST} language="rust" points={13} />
      <Code code={TYPESCRIPT} language="tsx" points={13} />
      <Note>{font.note}</Note>
      <Note>{PAIR_NOTE}</Note>
    </PairSheet>
  );
};

const PairSwitched: FC = () => {
  const [value, setValue] = useState("commit");
  const font = PAIR.find(f => f.value === value)!;

  return (
    <Page role="none">
      <SegmentedControl label="Font" options={PAIR} value={value} onChange={setValue} testID="mono-pair" />
      <Sheets role="none">
        {APPEARANCES.map(appearance => <Pair key={appearance} appearance={appearance} font={font} />)}
      </Sheets>
    </Page>
  );
};

const PairSideBySide: FC = () => (
  <Page role="none">
    {APPEARANCES.map(appearance => (
      <Sheets key={appearance} role="none">
        {PAIR.map(font => <Pair key={font.value} appearance={appearance} font={font} />)}
      </Sheets>
    ))}
  </Page>
);

const OPTIONS = { group: "Foundations/Type", size: "content", padding: 0, keywords: ["preview", "font", "mono"] } as const;

export const Pairing = entry("Commit Mono and Open Mono", () => <Preview><PairSwitched /></Preview>, OPTIONS);
export const PairCards = entry("Commit Mono and Open Mono side by side", () => <Preview><PairSideBySide /></Preview>, OPTIONS);
export const Switching = entry("Monospace fonts", () => <Preview><Switched /></Preview>, OPTIONS);
export const Cards = entry("Monospace fonts side by side", () => <Preview><SideBySide /></Preview>, OPTIONS);
export const Fallbacks = entry("Monospace fallback fonts", () => <Preview><FallbackSwitched /></Preview>, OPTIONS);
export const FallbackCards = entry("Monospace fallback fonts side by side", () => <Preview><FallbackSideBySide /></Preview>, OPTIONS);
