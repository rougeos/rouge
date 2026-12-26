// The panel of controls at the left of the window on the header navigation's entry (T545), for
// trying the header's look while the window is used (owner, 2026-12-23: "Make sure to have controls
// in the toolbar to the left of the content so that we can evaluate options"). A look to start from
// sets everything at once; every control under it changes one value of the look. The entry owns the
// values; this shows them and reports changes. The app is a choice of the panel too, so that a look
// is kept when going from Settings to Messages: Messages has no page to go back to and no panels, so
// the pattern and the edge the header starts from are off there. So is the window's shape around the
// header (windowShape.ts): with the header in the toolbar, what the bar holds takes the place of what
// scrolls under the header, as nothing does there.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, RadioGroup, Row, SegmentedControl, Select, Slider } from "@rouge-kit/components";
import { LOOKS, type HeaderLine, type HeaderLook, type HeaderMaterial, type HeaderPlacement, type LookId, type TitlePlace, type TitleWeight } from "./headerLook.ts";
import { PATTERNS } from "./navigationWindow.tsx";
import { ARRANGEMENTS, SHAPES, type Arrangement, type HeaderPattern, type ToolbarLook, type WindowShape } from "./windowShape.ts";

//
// Types.
//

/** The app the header is shown in. */
export type HeaderApp = "settings" | "messages";

//
// Props.
//

interface HeaderControlsProps {
  readonly app: HeaderApp;
  readonly shape: WindowShape;
  readonly look: HeaderLook;
  readonly toolbar: ToolbarLook;
  readonly pattern: HeaderPattern;
  readonly testID: string;
  readonly onApp: (app: HeaderApp) => void;
  readonly onShape: (shape: WindowShape) => void;
  readonly onLook: (look: HeaderLook) => void;
  readonly onToolbar: (toolbar: ToolbarLook) => void;
  readonly onPattern: (pattern: HeaderPattern) => void;
}

interface SectionProps {
  readonly title: string;
  readonly children: ReactNode;
}

interface NumberRowProps {
  readonly label: string;
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  /** The value as shown beside the slider. */
  readonly shown: string;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onChange: (value: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[280px]
  shrink-0
  self-start
  gap-5
  p-4
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const SectionLayout = tiwi(Column)`
  gap-2
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const Label = tiwi.text`
  w-12
  shrink-0
  text-xs
  text-secondary
`;

const Cell = tiwi.view`
  grow
  min-w-0
`;

const Value = tiwi.text`
  w-11
  shrink-0
  text-xs
  text-primary
  tabular-nums
  text-end
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Section: FC<SectionProps> = props => {
  const { title, children } = props;

  return (
    <SectionLayout role="group" aria-label={title}>
      <Heading role="heading">{title}</Heading>
      {children}
    </SectionLayout>
  );
};

const NumberRow: FC<NumberRowProps> = props => {
  const { label, value, min, max, step, shown, isDisabled, testID, onChange } = props;

  return (
    <Line role="none">
      <Label>{label}</Label>
      <Cell role="none">
        <Slider label={label} value={value} min={min} max={max} step={step} size="small" isDisabled={isDisabled} testID={testID} onChange={onChange} />
      </Cell>
      <Value>{shown}</Value>
    </Line>
  );
};

export const HeaderControls: FC<HeaderControlsProps> = props => {
  const { app, shape, look, toolbar, pattern, testID, onApp, onShape, onLook, onToolbar, onPattern } = props;
  const named = LOOKS.find((l) => (Object.keys(l.look) as (keyof HeaderLook)[]).every((k) => l.look[k] === look[k]));
  const set = (change: Partial<HeaderLook>) => onLook({ ...look, ...change });
  const setBar = (change: Partial<ToolbarLook>) => onToolbar({ ...toolbar, ...change });
  const isInToolbar = shape === "toolbar";
  const arrangement = ARRANGEMENTS.find((a) => (app === "messages" || a.pattern === pattern) && (Object.keys(a.toolbar) as (keyof ToolbarLook)[]).every((k) => a.toolbar[k] === toolbar[k]));
  const arrange = (id: Arrangement["id"] | "changed") => {
    const chosen = ARRANGEMENTS.find((a) => a.id === id);
    if (chosen) {
      onToolbar(chosen.toolbar);
      onPattern(chosen.pattern);
    }
  };
  // The path is a pattern of the header in the content only: it has no room beside a search field.
  const patterns = PATTERNS.filter((p) => !isInToolbar || p.value !== "path");
  const isBlurred = look.material === "blur" || look.material === "soft";

  return (
    <Layout role="group" aria-label="Header" testID={testID}>
      <Section title="App">
        <SegmentedControl<HeaderApp> label="App" value={app} size="small" hasEqualSegments testID={`${testID}-app`}
          options={[{ value: "settings", label: "Settings" }, { value: "messages", label: "Messages" }]} onChange={onApp} />
      </Section>
      <Section title="Window">
        <SegmentedControl<WindowShape> label="Window" value={shape} size="small" testID={`${testID}-shape`}
          options={SHAPES.map(({ value, label }) => ({ value, label }))} onChange={onShape} />
        <Note>{SHAPES.find((s) => s.value === shape)?.note}</Note>
      </Section>
      {isInToolbar ? (
        <Section title="Start From">
          <RadioGroup<Arrangement["id"] | "changed"> label="Start from" value={arrangement?.id ?? "changed"} testID={`${testID}-arrangements`}
            options={ARRANGEMENTS.map((a) => ({ value: a.id, label: a.label }))} onChange={arrange} />
          <Note>{arrangement?.note ?? "Your own values, below."}</Note>
        </Section>
      ) : (
        <Section title="Start From">
          <RadioGroup<LookId | "changed"> label="Start from" value={named?.id ?? "changed"} testID={`${testID}-looks`}
            options={LOOKS.map((l) => ({ value: l.id, label: l.label }))}
            onChange={(id) => onLook(LOOKS.find((l) => l.id === id)?.look ?? look)} />
          <Note>{named?.note ?? "Your own values, below."}</Note>
        </Section>
      )}
      <Section title="Title">
        <SegmentedControl<TitlePlace> label="Where the title is" value={look.titlePlace} size="small" hasEqualSegments testID={`${testID}-title-place`}
          options={[{ value: "header", label: "In the Header" }, { value: "page", label: "In the Page" }]} onChange={(titlePlace) => set({ titlePlace })} />
        <NumberRow label="Size" value={look.titleSize} min={13} max={34} step={1} shown={`${look.titleSize} pt`} isDisabled={false} testID={`${testID}-title-size`} onChange={(titleSize) => set({ titleSize })} />
        <SegmentedControl<TitleWeight> label="Weight" value={look.titleWeight} size="small" hasEqualSegments testID={`${testID}-title-weight`}
          options={[{ value: "500", label: "Medium" }, { value: "600", label: "Semibold" }, { value: "700", label: "Bold" }]} onChange={(titleWeight) => set({ titleWeight })} />
      </Section>
      {isInToolbar ? (
        <Section title="Toolbar">
          <SegmentedControl<ToolbarLook["titleAt"]> label="Where the title stands" value={toolbar.titleAt} size="small" hasEqualSegments testID={`${testID}-title-at`}
            options={[{ value: "center", label: "Title Centered" }, { value: "start", label: "Title at the Start" }]} onChange={(titleAt) => setBar({ titleAt })} />
          <SegmentedControl<ToolbarLook["searchAt"]> label="Where the search field is" value={toolbar.searchAt} size="small" hasEqualSegments testID={`${testID}-search-at`}
            options={[{ value: "sidebar", label: "Search in Sidebar" }, { value: "toolbar", label: "Search in Toolbar" }]} onChange={(searchAt) => setBar({ searchAt })} />
          <SegmentedControl<"shown" | "hidden"> label="Buttons at the end" value={toolbar.hasActions ? "shown" : "hidden"} size="small" hasEqualSegments testID={`${testID}-actions`}
            options={[{ value: "shown", label: "Two Buttons" }, { value: "hidden", label: "No Buttons" }]} onChange={(shown) => setBar({ hasActions: shown === "shown" })} />
          <NumberRow label="Height" value={toolbar.height} min={44} max={64} step={2} shown={`${toolbar.height} pt`} isDisabled={false} testID={`${testID}-bar-height`} onChange={(height) => setBar({ height })} />
        </Section>
      ) : (
        <>
          <Section title="Header">
            <SegmentedControl<HeaderLine> label="The title's line" value={look.line} size="small" hasEqualSegments isDisabled={shape !== "panel"} testID={`${testID}-line`}
              options={[{ value: "toolbar", label: "Toolbar's Line" }, { value: "header", label: "Its Own Middle" }]} onChange={(line) => set({ line })} />
            <NumberRow label="Height" value={look.height} min={28} max={80} step={2} shown={`${look.height} pt`} isDisabled={false} testID={`${testID}-height`} onChange={(height) => set({ height })} />
            <SegmentedControl<HeaderPlacement> label="Where it starts" value={look.placement} size="small" hasEqualSegments isDisabled={app === "messages"} testID={`${testID}-placement`}
              options={[{ value: "card", label: "Card's Edge" }, { value: "column", label: "Panels' Edge" }]} onChange={(placement) => set({ placement })} />
            <SegmentedControl<HeaderLook["controlSize"]> label="Size of the buttons" value={look.controlSize} size="small" hasEqualSegments testID={`${testID}-controls`}
              options={[{ value: "regular", label: "Buttons 24 pt" }, { value: "large", label: "Buttons 28 pt" }]} onChange={(controlSize) => set({ controlSize })} />
            <SegmentedControl<HeaderLook["backFill"]> label="Behind the buttons" value={look.backFill} size="small" hasEqualSegments testID={`${testID}-back-fill`}
              options={[{ value: "filled", label: "With Background" }, { value: "plain", label: "Icon Only" }]} onChange={(backFill) => set({ backFill })} />
          </Section>
          <Section title="Under the Header">
            <SegmentedControl<HeaderMaterial> label="What scrolls under the header" value={look.material} size="small" hasEqualSegments testID={`${testID}-material`}
              options={[{ value: "blur", label: "Blur" }, { value: "soft", label: "Soft" }, { value: "fade", label: "Fade" }, { value: "solid", label: "Solid" }]} onChange={(material) => set({ material })} />
            <NumberRow label="Blur" value={look.blur} min={0} max={40} step={1} shown={`${look.blur} pt`} isDisabled={!isBlurred} testID={`${testID}-blur`} onChange={(blur) => set({ blur })} />
            <NumberRow label="Color" value={look.tint} min={0} max={1} step={0.05} shown={`${Math.round(look.tint * 100)}%`} isDisabled={!isBlurred} testID={`${testID}-tint`} onChange={(tint) => set({ tint })} />
          </Section>
        </>
      )}
      <Section title="Pattern">
        <Select label="Pattern" value={pattern} size="small" width={248} isDisabled={app === "messages"} testID={`${testID}-pattern`}
          options={patterns.map(({ value, label }) => ({ value, label }))} onChange={(value) => onPattern(value as HeaderPattern)} />
      </Section>
    </Layout>
  );
};
