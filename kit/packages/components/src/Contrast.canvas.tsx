// Edges: before and after. The review found several edges too faint to see on some displays; each
// row shows what is drawn today and the stronger step proposed, as plain shapes with the exact
// classes, so the owner can choose before the components change.
import type { ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Text } from "./layout.tsx";

const Stage = tiwi.view`flex flex-col gap-4 p-6`;
const Label = tiwi.view`w-64`;
const Cell = tiwi.view`flex flex-row items-center justify-center w-40 h-12 rounded-lg corner-continuous`;

const Field = tiwi.view`w-32 h-6.5 rounded-lg corner-continuous border bg-surface-2`;
const Box = tiwi.view`size-3.5 rounded-box corner-continuous border bg-surface-1 dark:bg-fill-3`;
const Circle = tiwi.view`size-3.5 rounded-full border bg-surface-1 dark:bg-fill-3`;
const Track = tiwi.view`w-[38px] h-5 rounded-full corner-continuous`;
const Seg = tiwi.view`w-32 h-6.5 rounded-lg corner-continuous`;
const Light = tiwi.view`size-3 rounded-full bg-accent`;

const ROWS: { name: string; before: string; after: string; draw: (cls: string) => ReactNode; bar?: boolean }[] = [
  { name: "Field edge", before: "border-line-0 (7%)", after: "border-line-2 (20%)", draw: (c) => <Field className={c} /> },
  { name: "Checkbox edge", before: "border-line-2 (20%)", after: "border-line-3 (40%)", draw: (c) => <Box className={c} /> },
  { name: "Radio edge", before: "border-line-2 (20%)", after: "border-line-3 (40%)", draw: (c) => <Circle className={c} /> },
  { name: "Switch track, off", before: "bg-fill-4 (15%)", after: "bg-fill-5 (22%)", draw: (c) => <Track className={c} /> },
  { name: "Segmented track", before: "bg-fill-2 (6%)", after: "bg-fill-3 (10%)", draw: (c) => <Seg className={c} /> },
  { name: "Inactive window title", before: "text-tertiary (30%)", after: "text-secondary (58%)", draw: (c) => <text className={`text-xs font-semibold ${c}`}>Documents</text>, bar: true },
  // Chosen by the owner on 2026-12-18 and now what WindowFrame draws: the row stays as the record of
  // the two, with "before" no longer today's.
  { name: "Light on the title bar (adopted: the edge is now drawn)", before: "no edge", after: "border-hairline border-line-2", draw: (c) => <Light className={c} />, bar: true },
];
const cls = (s: string) => (s === "no edge" ? "" : s.replace(/ \([^)]*\)/g, ""));

export const Edges = entry("Edges: before and after", () => (
  <Stage>
    <Row $gap="4">
      <Label><Text $weight="medium">Edge</Text></Label>
      <view className="w-40"><Text $weight="medium">Before (today)</Text></view>
      <view className="w-40"><Text $weight="medium">After (proposed)</Text></view>
    </Row>
    {ROWS.map((r) => (
      <Row key={r.name} $gap="4">
        <Label>
          <Column $gap="0">
            <Text>{r.name}</Text>
            <Text $tone="tertiary">{`${r.before} → ${r.after}`}</Text>
          </Column>
        </Label>
        <Cell className={r.bar ? "bg-surface-2" : "bg-surface-1"}>{r.draw(cls(r.before))}</Cell>
        <Cell className={r.bar ? "bg-surface-2" : "bg-surface-1"}>{r.draw(cls(r.after))}</Cell>
      </Row>
    ))}
  </Stage>
), { group: "Foundations", size: "content" });
