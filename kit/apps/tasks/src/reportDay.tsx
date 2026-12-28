// A day of the coordinators' reports, in the details' column of the Reports section: the day,
// how many areas wrote a report and which did not, then one area's report at a time under a
// segmented control of the board's areas, in its order (the owner, T447: "One area at a time is
// fine."). The area picked is the window's, so it stays when another day is selected. What it
// shows of the folder comes from its controller, useReport (kit/docs/app-structure.md).
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import type { FC } from "react";
import { plural, t, Tr } from "@rouge-kit/intl";
import { dayTitle } from "./format.ts";
import type { TaskLinks } from "./markdown.tsx";
import { ReportSection } from "./reportSection.tsx";
import type { AreaRow } from "./store.ts";
import { useReport } from "./useReport.ts";

//
// Props.
//

interface ReportDayProps {
  readonly folder: string;
  /** `2026-12-21`. */
  readonly day: string;
  /** The board's areas, in its order. */
  readonly areas: readonly AreaRow[];
  /** The area picked; none: the first of the board's areas that wrote a report that day. */
  readonly area: string | undefined;
  readonly now: Date;
  readonly offset: number;
  readonly taskLinks: TaskLinks;
  readonly testID: string;
  readonly onPickArea: (area: string) => void;
}

//
// Style.
//

const Pane = tiwi(Column)`
  w-full
  px-6
  pt-5
  pb-8
  gap-4
`;

const Head = tiwi(Column)`
  w-full
  gap-1.5
`;

const Title = tiwi.text`
  w-full
  whitespace-normal
  text-lg
  font-semibold
  text-primary
`;

const Summary = tiwi.text`
  w-full
  whitespace-normal
  text-xs
  text-secondary
`;

const Picker = tiwi(Row)`
  items-center
  w-full
  gap-3
`;

const Coordinator = tiwi.text`
  grow
  w-0
  truncate
  text-xs
  text-secondary
  text-end
`;

const Separator = tiwi.view`
  w-full
  h-px
  bg-line-0
`;

//
// Component.
//

export const ReportDay: FC<ReportDayProps> = props => {
  const { folder, day, areas, area, now, offset, taskLinks, testID, onPickArea } = props;
  const { reports } = useReport(folder, day);
  // Every area of the board, in its order, with its report or none; then a report from an area
  // the board does not list, by its id.
  const sections = [
    ...areas.map((a) => ({ id: a.aid, name: a.name, coordinator: a.coordinator, report: reports.find((r) => r.area === a.aid) })),
    ...reports.filter((r) => !areas.some((a) => a.aid === r.area)).map((r) => ({ id: r.area, name: r.area, coordinator: undefined, report: r })),
  ];
  const shown = sections.find((s) => s.id === area) ?? sections.find((s) => s.report) ?? sections[0];
  const reportCount = plural(reports.length, { one: "# report", other: "# reports" });
  const missing = sections.filter((s) => !s.report).map((s) => s.name).join(", ");
  const title = dayTitle(day, now, offset);
  const coordinator = shown?.report?.coordinator ?? shown?.coordinator ?? "";
  return (
    <Pane role="none" testID={testID}>
      <Head role="none">
        <Title role="heading" testID={`${testID}-title`}>{title}</Title>
        <Summary testID={`${testID}-summary`}>
          {missing ? <Tr>{reportCount} · none from {missing}</Tr> : <Tr>{reportCount}, one from each area</Tr>}
        </Summary>
      </Head>
      {shown ? (
        <>
          <Picker role="none">
            <SegmentedControl label={t`Area`} value={shown.id} options={sections.map((s) => ({ value: s.id, label: s.name }))}
              testID={`${testID}-areas`} onChange={onPickArea} />
            <Coordinator testID={`${testID}-coordinator`}>{coordinator}</Coordinator>
          </Picker>
          <Separator role="none" />
          <ReportSection key={shown.id} name={shown.name} body={shown.report?.body} problem={shown.report?.problem ?? undefined}
            taskLinks={taskLinks} testID={`${testID}-${shown.id}`} />
        </>
      ) : null}
    </Pane>
  );
};
