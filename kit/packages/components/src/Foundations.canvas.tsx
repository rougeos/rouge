// Foundations: text and the type scale, fade and middle truncation, rows and columns, icons, corners and the radius ladder.
import type { FC, ReactNode } from "react";
import { entry, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { Preview } from "./preview.tsx";

//
// Constants.
//

const shown = ["folder", "folderOpen", "file", "fileText", "image", "search", "settings", "trash2", "pencil", "copy", "share", "star", "heart", "bell", "user", "users", "lock", "house", "calendar", "clock", "play", "pause", "mic", "send", "messageCircle", "panelLeft", "appWindow", "squareTerminal", "batteryFull", "volume2", "sun", "moon", "eye", "funnel", "info", "triangleAlert"] as const;
const lines = ["plus", "x", "check", "minus", "chevronDown", "chevronRight", "arrowLeft", "ellipsis", "link", "refreshCw", "download", "paperclip"] as const;

// Every icon that has a filled twin: the outline and the twin side by side at 14, 16, 20 and 24 px,
// at the controls' stroke, for reviewing the twins (kit/design/icons/lucide-filled/). Look at it
// with `--appearance both` for light and dark.
const twinned = [...new Set(Object.values(icons))]
  .filter((i): i is icons.FilledIcon => typeof i === "object" && !!(i as icons.Icon).f)
  .sort((a, b) => a.name.localeCompare(b.name));

// Above them, five twins in place: a toolbar at 14 px (regular) and 16 px (large), each icon
// outline at rest and its twin while checked (the share, calendar and copy twins were redrawn
// for these sizes, T043).
const IN_TOOLBAR = { share: icons.share, calendar: icons.calendar, copy: icons.copy, folder: icons.folder, star: icons.star } as const;

// Continuous corners against an exact rendering of the curve (test/corners-vs-reference.mjs):
// solid boxes at each radius the design uses, and a pill, each labelled with its radius.
const CORNER_BOXES = ["r4", "r8", "r10", "r12", "r16", "r24", "pill"] as const;

const compared = ["settings", "search", "folder", "x", "plus", "check", "chevronDown", "trash2", "share", "link", "calendar", "messageCircle"] as const;

//
// Props.
//

interface RadiusProps {
  readonly name: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Stack4 = tiwi(Column)`
  gap-4
`;

const Line4 = tiwi(Row)`
  items-center
  gap-4
`;

const TruncateBox = tiwi.view`
  w-40
  border
  border-line-1
  px-1.75
  h-6.5
  flex
  items-center
`;

const FadeBox = tiwi(Row)`
  w-40
  border
  border-line-1
  px-1.75
  h-6.5
  items-center
`;

const ClampBox = tiwi(Row)`
  w-40
  border
  border-line-1
  px-1.75
  py-1
`;

const Glass = tiwi(Row)`
  p-3
  bg-linear-to-r
  from-[#e04040]
  to-[#4060e0]
`;

const Pane = tiwi(Column)`
  gap-2
  p-2
  bg-white/40
  dark:bg-black/40
`;

const FadedText = tiwi(Text)`
  truncate-fade
`;

const ClampedText = tiwi(Text)`
  whitespace-normal
  line-clamp-2
  truncate-fade
`;

const FileName = tiwi(Text)`
  truncate-middle
`;

const FileNameOnTwoLines = tiwi(Text)`
  w-full
  text-center
  line-clamp-2
  truncate-middle
`;

const IconNameBox = tiwi(Row)`
  w-27
  border
  border-line-1
  px-1.75
  py-1
`;

const EdgeBox = tiwi(Column)`
  w-40
  edge-fade-e-6
`;

const NoteBox = tiwi(Column)`
  w-40
  edge-fade-e-6
  edge-fade-inset-e-10
  edge-fade-band-e-b-5
`;

const EdgeBar = tiwi.view`
  w-full
  h-5
  shrink-0
  bg-black
  dark:bg-white
`;

const Stack1 = tiwi(Column)`
  gap-1
`;

const CodeXs = tiwi.text`
  font-mono
  text-code-xs
  text-primary
`;

const CodeSm = tiwi.text`
  font-mono
  text-code-sm
  text-primary
`;

const Line6 = tiwi(Row)`
  items-center
  gap-6
`;

const Digits = tiwi.view`
  flex
  flex-col
  items-end
`;

const TabularDigits = tiwi.view`
  flex
  flex-col
  items-end
  tabular-nums
`;

const Digit = tiwi.text`
  text-xs
  text-primary
`;

const Top6 = tiwi(Row)`
  items-start
  gap-6
`;

const Stack2 = tiwi(Column)`
  gap-2
`;

const Chip = tiwi.view`
  h-6.5
  px-2
  bg-fill-2
  rounded-lg
  corner-continuous
  flex
  items-center
`;

const Line2 = tiwi(Row)`
  items-center
  gap-2
`;

const NarrowBox = tiwi.view`
  w-32
  border
  border-line-1
  p-0.75
`;

const IconWrap = tiwi(Row)`
  items-center
  gap-3
  flex-wrap
`;

const Line3 = tiwi(Row)`
  items-center
  gap-3
`;

const AccentInk = tiwi.view`
  text-accent
`;

const DangerInk = tiwi.view`
  text-danger
`;

const TertiaryInk = tiwi.view`
  text-tertiary
`;

const Stack6 = tiwi(Column)`
  gap-6
`;

const Twins = tiwi(Row)`
  items-start
  gap-6
  flex-wrap
  w-[1240px]
`;

const Twin = tiwi(Column)`
  gap-1
  w-[290px]
`;

const Line1 = tiwi(Row)`
  items-center
  gap-1
`;

const RadiusBox = tiwi(Column)`
  gap-2
  items-center
  w-20
`;

const CircularCorner = tiwi.view`
  w-[200px]
  h-[120px]
  rounded-[40px]
  bg-inverse
`;

const ContinuousCorner = tiwi.view`
  w-[200px]
  h-[120px]
  rounded-[40px]
  corner-continuous
  bg-inverse
`;

const ContinuousPill = tiwi.view`
  w-[200px]
  h-[52px]
  rounded-full
  corner-continuous
  bg-inverse
`;

const Radii = tiwi(Row)`
  items-end
  gap-3
  flex-wrap
  w-[840px]
`;

const FullSample = tiwi.view`
  h-8
  w-16
  rounded-full
  corner-continuous
  bg-fill-3
`;

const RadiusSample = tiwi.view`
  size-16
  corner-continuous
  bg-fill-3

  ${{
    radius: {
      base: "rounded",
      md: "rounded-md",
      lg: "rounded-lg",
      xl: "rounded-xl",
      "2xl": "rounded-2xl",
      "3xl": "rounded-3xl",
      window: "rounded-window",
      "4xl": "rounded-4xl",
    },
  }}
`;

const CornerBox = tiwi.view`
  h-12
  corner-continuous
  bg-inverse

  ${{
    radius: {
      r4: "rounded-[4px]",
      r8: "rounded-[8px]",
      r10: "rounded-[10px]",
      r12: "rounded-[12px]",
      r16: "rounded-[16px]",
      r24: "rounded-[24px]",
      pill: "rounded-full",
    },
    pill: {
      no: "w-16",
      yes: `
        w-24
        h-[26px]
      `,
    },
    $defaultVariants: { pill: "no" },
  }}
`;

// The same boxes without the continuous choice, in a second row: plain circular arcs, which the
// continuous-corner curve must leave untouched (checked against an earlier rendering).
const ArcBox = tiwi.view`
  h-12
  bg-inverse

  ${{
    radius: {
      r4: "rounded-[4px]",
      r8: "rounded-[8px]",
      r10: "rounded-[10px]",
      r12: "rounded-[12px]",
      r16: "rounded-[16px]",
      r24: "rounded-[24px]",
      pill: "rounded-full",
    },
    pill: {
      no: "w-16",
      yes: `
        w-24
        h-[26px]
      `,
    },
    $defaultVariants: { pill: "no" },
  }}
`;

//
// Component.
//

const Radius: FC<RadiusProps> = props => {
  const { name, children } = props;
  return <RadiusBox>{children}<Text $size="xs" $tone="secondary">{name}</Text></RadiusBox>;
};

// Fade truncation (packages/style/README.md, "Fade truncation"; T315): a title cut by its row
// fades at its end in place of an ellipsis, one that fits does not, a Hebrew one fades at its
// left; over the page and over a translucent pane, where the fade must show the pane, not a
// lighter patch. The two-line clamp fades its second line's end in place of the ellipsis. Then the
// edge fade of any element (packages/style/README.md, "Edge fade"): a bar faded toward its end,
// and the notification case, three lines of which the last fades out 40 pt before the end.
const FadeSet: FC = () => (
  <Stack1>
    <FadeBox><FadedText>A title much too long for the box it is in</FadedText></FadeBox>
    <FadeBox><FadedText>Fits</FadedText></FadeBox>
    <FadeBox><FadedText>כותרת ארוכה מדי בשביל השורה שלה</FadedText></FadeBox>
    <FadeBox><Text $truncate>A title much too long for the box it is in</Text></FadeBox>
    <ClampBox><ClampedText>A title much too long for the box it is in, wrapped onto a second line and cut</ClampedText></ClampBox>
    <EdgeBox><EdgeBar /></EdgeBox>
    <NoteBox>
      <Text>Your build finished.</Text>
      <Text>All the checks passed on both machines.</Text>
      <Text>Open it to see what changed in the build</Text>
    </NoteBox>
  </Stack1>
);

// Middle truncation (packages/style/README.md, "Middle truncation"; T861): two revisions of a file
// stay apart in a row and under a large icon; the cut never falls inside an emoji or an accented
// letter; a name that fits is whole.
const MiddleSet: FC = () => (
  <Stack1>
    <FadeBox><FileName>North coast survey 2026 rev 1.pdf</FileName></FadeBox>
    <FadeBox><FileName>North coast survey 2026 rev 2.pdf</FileName></FadeBox>
    <FadeBox><Text $truncate>North coast survey 2026 rev 2.pdf</Text></FadeBox>
    <FadeBox><FileName>Été 👩‍💻👍🏽 résumé de l’équipe 🇫🇷 rév.pdf</FileName></FadeBox>
    <FadeBox><FileName>סקר החוף הצפוני לשנת 2026 גרסה 2.pdf</FileName></FadeBox>
    <FadeBox><FileName>Notes.txt</FileName></FadeBox>
    <IconNameBox><FileNameOnTwoLines>North coast survey 2026 rev 1.pdf</FileNameOnTwoLines></IconNameBox>
    <IconNameBox><FileNameOnTwoLines>North coast survey 2026 rev 2.pdf</FileNameOnTwoLines></IconNameBox>
  </Stack1>
);

//
// Entries.
//

export const TextLadder = entry("Text", () => (
  <Stack4>
    {variants(
      { "xs 13/18": "xs" as const, "sm 14/20": "sm" as const, "base 16/24": "base" as const, "lg 18/28": "lg" as const, "xl 20/28": "xl" as const },
      { Primary: "primary" as const, Secondary: "secondary" as const, Tertiary: "tertiary" as const },
      (size, tone) => <Text $size={size} $tone={tone}>Hamburgefonstiv</Text>,
      { columnWidth: 150 },
    )}
    <Line4>
      <TruncateBox>
        <Text $truncate>A label much too long for the box it is in</Text>
      </TruncateBox>
      <Text $mono>const x = 0; // Fira Code, no ligatures: != =&gt; ===</Text>
      <Text>Regular 400</Text>
      <Text $weight="medium">Medium 500</Text>
      <Text $weight="semibold">Semibold 600</Text>
    </Line4>
    <Stack1>
      <CodeXs>text-code-xs 12/18: const total = items.length;</CodeXs>
      <CodeSm>text-code-sm 13/20: const total = items.length;</CodeSm>
    </Stack1>
    <Line6>
      <Digits testID="digits-proportional">
        {["1,111", "8,888", "4,070"].map((n) => <Digit key={n}>{n}</Digit>)}
      </Digits>
      <TabularDigits testID="digits-tabular">
        {["1,111", "8,888", "4,070"].map((n) => <Digit key={n}>{n}</Digit>)}
      </TabularDigits>
      <Text $tone="tertiary">Digits: the font's own widths, then tabular-nums (equal widths, for counts and columns).</Text>
    </Line6>
  </Stack4>
), { group: "Foundations/Type", size: "content" });

export const MiddleTruncation = entry("Middle truncation", () => <MiddleSet />, { group: "Foundations/Type", size: "content" });

export const FadeTruncation = entry("Fade truncation", () => (
  <Line4>
    <FadeSet />
    <Glass><Pane><FadeSet /></Pane></Glass>
  </Line4>
), { group: "Foundations/Type", size: "content" });

export const RowsAndColumns = entry("Row and Column", () => (
  <Top6>
    <Stack2>
      {["One", "Two", "Three"].map((t) => <Chip key={t}><Text>{t}</Text></Chip>)}
    </Stack2>
    <Line2>
      {["One", "Two", "Three"].map((t) => <Chip key={t}><Text>{t}</Text></Chip>)}
    </Line2>
    <NarrowBox>
      <Line2><Text $truncate>A row never grows wider than its space</Text><Text $tone="secondary">⌘K</Text></Line2>
    </NarrowBox>
  </Top6>
), { group: "Foundations/Layout", size: "content" });

export const Icons = entry("Icons", () => (
  <Stack4>
    {[14, 16].map((size) => (
      <Stack2 key={size}>
        <Text $tone="secondary">{size} px, stroke 1.75: outline, then the filled twin</Text>
        <IconWrap>
          {shown.map((n) => <Icon key={n} icon={icons[n]} size={size} />)}
        </IconWrap>
        <IconWrap>
          {shown.map((n) => <Icon key={n} icon={icons[n]} isFilled size={size} />)}
        </IconWrap>
        <Line3>
          {lines.map((n) => <Icon key={n} icon={icons[n]} size={size} />)}
        </Line3>
      </Stack2>
    ))}
    <Line4>
      <AccentInk><Icon icon={icons.star} isFilled size={16} /></AccentInk>
      <DangerInk><Icon icon={icons.triangleAlert} size={16} /></DangerInk>
      <TertiaryInk><Icon icon={icons.info} size={16} /></TertiaryInk>
      <Icon icon={icons.folder} size={48} stroke={1} />
    </Line4>
  </Stack4>
), { group: "Foundations/Icons", size: "content" });

export const IconTwins = entry("Icon twins", () => (
  <Stack6>
    <Preview>
      {variants(
        { "14 px": { size: "regular" as const }, "16 px": { size: "large" as const } },
        { "Outline (rest)": { isChecked: false }, "Twin (checked)": { isChecked: true } },
        (row, col) => (
          <ToolbarGroup label="Toolbar">
            {Object.entries(IN_TOOLBAR).map(([n, i]) => (
              <IconButton key={n} icon={i} label={n} size={row.size} isChecked={col.isChecked} isIconFilled={col.isChecked} />
            ))}
          </ToolbarGroup>
        ),
        { columnWidth: 200, labelWidth: 110 },
      )}
    </Preview>
  <Twins>
    {twinned.map((i) => (
      <Twin key={i.name}>
        <Text $size="xs" $tone="tertiary" $truncate>{i.name}</Text>
        <Line2>
          {[14, 16, 20, 24].map((s) => (
            <Line1 key={s}>
              <Icon icon={i} size={s} label={`${i.name}@${s}`} />
              <Icon icon={i} isFilled size={s} label={`${i.name}-filled@${s}`} />
            </Line1>
          ))}
        </Line2>
      </Twin>
    ))}
  </Twins>
  </Stack6>
), { group: "Foundations/Icons", size: "content" });

// The corner check: the same shape with circular and with continuous corners, outlined, large, so
// the snapshot test can compare the curve with a circular arc (test/measure.test.mjs). Under it,
// the radius tokens (theme.css), with continuous corners as the components draw them.
export const Corners = entry("Corners", () => (
  <Preview>
    <Stack6>
    <Top6>
      <CircularCorner testID="corner-circular" role="image" aria-label="corner-circular" />
      <ContinuousCorner testID="corner-continuous" role="image" aria-label="corner-continuous" />
      <ContinuousPill testID="pill-continuous" role="image" aria-label="pill-continuous" />
    </Top6>
    <Radii>
      <Radius name="rounded · 6"><RadiusSample $radius="base" /></Radius>
      <Radius name="md · 8"><RadiusSample $radius="md" /></Radius>
      <Radius name="lg · 10"><RadiusSample $radius="lg" /></Radius>
      <Radius name="xl · 12"><RadiusSample $radius="xl" /></Radius>
      <Radius name="2xl · 14"><RadiusSample $radius="2xl" /></Radius>
      <Radius name="3xl · 16"><RadiusSample $radius="3xl" /></Radius>
      <Radius name="window · 18"><RadiusSample $radius="window" /></Radius>
      <Radius name="4xl · 20"><RadiusSample $radius="4xl" /></Radius>
      <Radius name="full"><FullSample /></Radius>
    </Radii>
    </Stack6>
  </Preview>
), { group: "Foundations/Corners", size: "content" });

export const CornerOutlines = entry("Corner outlines", () => (
  <Stack6>
    <Top6>
      {CORNER_BOXES.map((label) => (
        <CornerBox key={label} $radius={label} $pill={label === "pill" ? "yes" : "no"} role="image" aria-label={`corner@${label}`} />
      ))}
    </Top6>
    <Top6>
      {CORNER_BOXES.map((label) => (
        <ArcBox key={label} $radius={label} $pill={label === "pill" ? "yes" : "no"} role="image" aria-label={`arc@${label}`} />
      ))}
    </Top6>
  </Stack6>
), { group: "Lab/Fixtures", size: "content", hidden: true });

// Icons against a reference renderer: each icon labelled, at 14 and 16 px, so test/icons-vs-resvg.mjs
// can compare our rendering with resvg's rendering of the same SVG at the same size and scale.
export const IconReference = entry("Icons against resvg", () => (
  <Stack4>
    {[14, 16].map((size) => (
      <Line4 key={size}>
        {compared.map((n) => <Icon key={n} icon={icons[n]} size={size} label={`${n}@${size}`} />)}
        {compared.map((n) => icons[n].f ? <Icon key={`${n}-f`} icon={icons[n] as icons.FilledIcon} isFilled size={size} label={`${n}-filled@${size}`} /> : null)}
      </Line4>
    ))}
  </Stack4>
), { group: "Lab/Fixtures", size: "content", hidden: true });
