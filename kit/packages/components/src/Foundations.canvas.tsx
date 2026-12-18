// Foundations: text and the type scale, rows and columns, icons, corners and the radius ladder.
import type { ReactNode } from "react";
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

export const TextLadder = entry("Text", () => (
  <Column className="gap-4">
    {variants(
      { "xs 13/18": "xs" as const, "sm 14/20": "sm" as const, "base 16/24": "base" as const, "lg 18/28": "lg" as const, "xl 20/28": "xl" as const },
      { Primary: "primary" as const, Secondary: "secondary" as const, Tertiary: "tertiary" as const },
      (size, tone) => <Text $size={size} $tone={tone}>Hamburgefonstiv</Text>,
      { columnWidth: 150 },
    )}
    <Row className="items-center gap-4">
      <view className="w-40 border border-line-1 px-1.75 h-6.5 flex items-center">
        <Text $truncate>A label much too long for the box it is in</Text>
      </view>
      <Text $mono>const x = 0; // Fira Code, no ligatures: != =&gt; ===</Text>
      <Text>Regular 400</Text>
      <Text $weight="medium">Medium 500</Text>
      <Text $weight="semibold">Semibold 600</Text>
    </Row>
    <Column className="gap-1">
      <text className="font-mono text-code-xs text-primary">text-code-xs 12/18: const total = items.length;</text>
      <text className="font-mono text-code-sm text-primary">text-code-sm 13/20: const total = items.length;</text>
    </Column>
    <Row className="items-center gap-6">
      <view className="flex flex-col items-end" testID="digits-proportional">
        {["1,111", "8,888", "4,070"].map((n) => <text key={n} className="text-xs text-primary">{n}</text>)}
      </view>
      <view className="flex flex-col items-end tabular-nums" testID="digits-tabular">
        {["1,111", "8,888", "4,070"].map((n) => <text key={n} className="text-xs text-primary">{n}</text>)}
      </view>
      <Text $tone="tertiary">Digits: the font's own widths, then tabular-nums (equal widths, for counts and columns).</Text>
    </Row>
  </Column>
), { group: "Foundations/Type", size: "content" });

export const RowsAndColumns = entry("Row and Column", () => (
  <Row className="items-start gap-6">
    <Column className="gap-2">
      {["One", "Two", "Three"].map((t) => <view key={t} className="h-6.5 px-2 bg-fill-2 rounded-lg corner-continuous flex items-center"><Text>{t}</Text></view>)}
    </Column>
    <Row className="items-center gap-2">
      {["One", "Two", "Three"].map((t) => <view key={t} className="h-6.5 px-2 bg-fill-2 rounded-lg corner-continuous flex items-center"><Text>{t}</Text></view>)}
    </Row>
    <view className="w-32 border border-line-1 p-0.75">
      <Row className="items-center gap-2"><Text $truncate>A row never grows wider than its space</Text><Text $tone="secondary">⌘K</Text></Row>
    </view>
  </Row>
), { group: "Foundations/Layout", size: "content" });

const shown = ["folder", "folderOpen", "file", "fileText", "image", "search", "settings", "trash2", "pencil", "copy", "share", "star", "heart", "bell", "user", "users", "lock", "house", "calendar", "clock", "play", "pause", "mic", "send", "messageCircle", "panelLeft", "appWindow", "squareTerminal", "batteryFull", "volume2", "sun", "moon", "eye", "funnel", "info", "triangleAlert"] as const;
const lines = ["plus", "x", "check", "minus", "chevronDown", "chevronRight", "arrowLeft", "ellipsis", "link", "refreshCw", "download", "paperclip"] as const;

export const Icons = entry("Icons", () => (
  <Column className="gap-4">
    {[14, 16].map((size) => (
      <Column key={size} className="gap-2">
        <Text $tone="secondary">{size} px, stroke 1.75: outline, then the filled twin</Text>
        <Row className="items-center gap-3 flex-wrap">
          {shown.map((n) => <Icon key={n} icon={icons[n]} size={size} />)}
        </Row>
        <Row className="items-center gap-3 flex-wrap">
          {shown.map((n) => <Icon key={n} icon={icons[n]} isFilled size={size} />)}
        </Row>
        <Row className="items-center gap-3">
          {lines.map((n) => <Icon key={n} icon={icons[n]} size={size} />)}
        </Row>
      </Column>
    ))}
    <Row className="items-center gap-4">
      <view className="text-accent"><Icon icon={icons.star} isFilled size={16} /></view>
      <view className="text-danger"><Icon icon={icons.triangleAlert} size={16} /></view>
      <view className="text-tertiary"><Icon icon={icons.info} size={16} /></view>
      <Icon icon={icons.folder} size={48} stroke={1} />
    </Row>
  </Column>
), { group: "Foundations/Icons", size: "content" });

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
export const IconTwins = entry("Icon twins", () => (
  <Column className="gap-6">
    <Preview>
      {variants(
        { "14 px": { size: "regular" as const }, "16 px": { size: "large" as const } },
        { "Outline (rest)": { checked: false }, "Twin (checked)": { checked: true } },
        (row, col) => (
          <ToolbarGroup label="Toolbar">
            {Object.entries(IN_TOOLBAR).map(([n, i]) => (
              <IconButton key={n} icon={i} label={n} {...row} isChecked={col.checked} isIconFilled={col.checked} />
            ))}
          </ToolbarGroup>
        ),
        { columnWidth: 200, labelWidth: 110 },
      )}
    </Preview>
  <Row className="items-start gap-6 flex-wrap w-[1240px]">
    {twinned.map((i) => (
      <Column key={i.name} className="gap-1 w-[290px]">
        <Text $size="xs" $tone="tertiary" $truncate>{i.name}</Text>
        <Row className="items-center gap-2">
          {[14, 16, 20, 24].map((s) => (
            <Row key={s} className="items-center gap-1">
              <Icon icon={i} size={s} label={`${i.name}@${s}`} />
              <Icon icon={i} isFilled size={s} label={`${i.name}-filled@${s}`} />
            </Row>
          ))}
        </Row>
      </Column>
    ))}
  </Row>
  </Column>
), { group: "Foundations/Icons", size: "content" });

// The corner check: the same shape with circular and with continuous corners, outlined, large, so
// the snapshot test can compare the curve with a circular arc (test/measure.test.mjs). Under it,
// the radius tokens (theme.css), with continuous corners as the components draw them.
function Radius({ name, children }: { name: string; children: ReactNode }) {
  return <Column className="gap-2 items-center w-20">{children}<Text $size="xs" $tone="secondary">{name}</Text></Column>;
}
export const Corners = entry("Corners", () => (
  <Preview>
    <Column className="gap-6">
    <Row className="items-start gap-6">
      <view testID="corner-circular" role="image" aria-label="corner-circular" className="w-[200px] h-[120px] rounded-[40px] bg-inverse" />
      <view testID="corner-continuous" role="image" aria-label="corner-continuous" className="w-[200px] h-[120px] rounded-[40px] corner-continuous bg-inverse" />
      <view testID="pill-continuous" role="image" aria-label="pill-continuous" className="w-[200px] h-[52px] rounded-full corner-continuous bg-inverse" />
    </Row>
    <Row className="items-end gap-3 flex-wrap w-[840px]">
      <Radius name="rounded · 6"><view className="size-16 rounded corner-continuous bg-fill-3" /></Radius>
      <Radius name="md · 8"><view className="size-16 rounded-md corner-continuous bg-fill-3" /></Radius>
      <Radius name="lg · 10"><view className="size-16 rounded-lg corner-continuous bg-fill-3" /></Radius>
      <Radius name="xl · 12"><view className="size-16 rounded-xl corner-continuous bg-fill-3" /></Radius>
      <Radius name="2xl · 14"><view className="size-16 rounded-2xl corner-continuous bg-fill-3" /></Radius>
      <Radius name="3xl · 16"><view className="size-16 rounded-3xl corner-continuous bg-fill-3" /></Radius>
      <Radius name="window · 18"><view className="size-16 rounded-window corner-continuous bg-fill-3" /></Radius>
      <Radius name="4xl · 20"><view className="size-16 rounded-4xl corner-continuous bg-fill-3" /></Radius>
      <Radius name="full"><view className="h-8 w-16 rounded-full corner-continuous bg-fill-3" /></Radius>
    </Row>
    </Column>
  </Preview>
), { group: "Foundations/Corners", size: "content" });

// Continuous corners against an exact rendering of the curve (test/corners-vs-reference.mjs):
// solid boxes at each radius the design uses, and a pill, each labelled with its radius.
const CORNER_BOXES = [
  ["r4", "rounded-[4px]"], ["r8", "rounded-[8px]"], ["r10", "rounded-[10px]"], ["r12", "rounded-[12px]"],
  ["r16", "rounded-[16px]"], ["r24", "rounded-[24px]"], ["pill", "rounded-full"],
] as const;
const CornerBox = tiwi.view`h-12 corner-continuous bg-inverse ${{ pill: { no: "w-16", yes: "w-24 h-[26px]" }, $defaultVariants: { pill: "no" } }}`;
// The same boxes without the continuous choice, in a second row: plain circular arcs, which the
// continuous-corner curve must leave untouched (checked against an earlier rendering).
const ArcBox = tiwi.view`h-12 bg-inverse ${{ pill: { no: "w-16", yes: "w-24 h-[26px]" }, $defaultVariants: { pill: "no" } }}`;
export const CornerOutlines = entry("Corner outlines", () => (
  <Column className="gap-6">
    <Row className="items-start gap-6">
      {CORNER_BOXES.map(([label, radius]) => (
        <CornerBox key={label} $pill={label === "pill" ? "yes" : "no"} className={radius} role="image" aria-label={`corner@${label}`} />
      ))}
    </Row>
    <Row className="items-start gap-6">
      {CORNER_BOXES.map(([label, radius]) => (
        <ArcBox key={label} $pill={label === "pill" ? "yes" : "no"} className={radius} role="image" aria-label={`arc@${label}`} />
      ))}
    </Row>
  </Column>
), { group: "Lab/Fixtures", size: "content", hidden: true });

// Icons against a reference renderer: each icon labelled, at 14 and 16 px, so test/icons-vs-resvg.mjs
// can compare our rendering with resvg's rendering of the same SVG at the same size and scale.
const compared = ["settings", "search", "folder", "x", "plus", "check", "chevronDown", "trash2", "share", "link", "calendar", "messageCircle"] as const;
export const IconReference = entry("Icons against resvg", () => (
  <Column className="gap-4">
    {[14, 16].map((size) => (
      <Row key={size} className="items-center gap-4">
        {compared.map((n) => <Icon key={n} icon={icons[n]} size={size} label={`${n}@${size}`} />)}
        {compared.map((n) => icons[n].f ? <Icon key={`${n}-f`} icon={icons[n] as icons.FilledIcon} isFilled size={size} label={`${n}-filled@${size}`} /> : null)}
      </Row>
    ))}
  </Column>
), { group: "Lab/Fixtures", size: "content", hidden: true });
