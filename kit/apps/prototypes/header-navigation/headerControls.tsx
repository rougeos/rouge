// The panel of controls at the left of the window on the header navigation's entry (T545), for trying what
// is still open while the window is used (owner, 2026-12-23: "Make sure to have controls in the toolbar to
// the left of the content so that we can evaluate options"). The entry owns the values; this shows them
// and reports changes.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import type { HeaderSpacing } from "./headerSpacing.ts";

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
  readonly spacing: HeaderSpacing;
  readonly testID: string;
  readonly onApp: (app: HeaderApp) => void;
  readonly onSpacing: (spacing: HeaderSpacing) => void;
}

interface SectionProps {
  readonly title: string;
  readonly children: ReactNode;
}

interface PointsRowProps {
  readonly label: string;
  readonly value: number;
  readonly min: number;
  readonly max: number;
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

const PointsRow: FC<PointsRowProps> = props => {
  const { label, value, min, max, testID, onChange } = props;

  return (
    <Line role="none">
      <Cell role="none">
        <Slider label={label} value={value} min={min} max={max} step={1} size="small" testID={testID} onChange={onChange} />
      </Cell>
      <Value>{`${value} pt`}</Value>
    </Line>
  );
};

export const HeaderControls: FC<HeaderControlsProps> = props => {
  const { app, spacing, testID, onApp, onSpacing } = props;

  return (
    <Layout role="group" aria-label="Header" testID={testID}>
      <Section title="App">
        <SegmentedControl<HeaderApp> label="App" value={app} size="small" hasEqualSegments testID={`${testID}-app`}
          options={[{ value: "settings", label: "Settings" }, { value: "messages", label: "Messages" }]} onChange={onApp} />
      </Section>
      <Section title="Between the Toolbar's Buttons">
        <PointsRow label="Between the toolbar's buttons" value={spacing.buttonGap} min={2} max={12} testID={`${testID}-gap`} onChange={(buttonGap) => onSpacing({ ...spacing, buttonGap })} />
        <Note>For every toolbar, Files included. They have 10 today.</Note>
      </Section>
      <Section title="Top and Bottom of the Panel">
        <PointsRow label="Top and bottom of the panel" value={spacing.panelInset} min={8} max={48} testID={`${testID}-inset`} onChange={(panelInset) => onSpacing({ ...spacing, panelInset })} />
        <Note>{app === "settings" ? "The sides have 24. It was 12." : "The sides have 16. It was 0 above and 12 below."}</Note>
      </Section>
    </Layout>
  );
};
