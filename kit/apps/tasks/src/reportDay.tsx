// A day of the coordinators' reports, in the details' column of the Reports section: the day,
// how many areas wrote a report and which did not, then each area's report in the board's order
// of areas, one after the other, or one at a time under a segmented control of the areas (the
// two are put to the owner in T447's design round). What it shows of the folder comes from its
// controller, useReport (kit/docs/app-structure.md).
import { tiwi } from "@rouge-kit/style";
import { Column, SegmentedControl } from "@rouge-kit/components";
import { Fragment, useState, type FC } from "react";
import { plural, t, Tr } from "@rouge-kit/intl";
import { dayTitle } from "./format.ts";
import type { TaskLinks } from "./markdown.tsx";
import { ReportSection } from "./reportSection.tsx";
import type { AreaRow } from "./store.ts";
import { useReport } from "./useReport.ts";

//
// Types.
//

/** The day's reports one after the other, or one area at a time. */
export type ReportsLayout = "stacked" | "picker";

//
// Props.
//

interface ReportDayProps {
  readonly folder: string;
  /** `2026-12-21`. */
  readonly day: string;
  /** The board's areas, in its order. */
  readonly areas: readonly AreaRow[];
  readonly layout: ReportsLayout;
  readonly now: Date;
  readonly offset: number;
  readonly taskLinks: TaskLinks;
  readonly testID: string;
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

const Separator = tiwi.view`
  w-full
  h-px
  bg-line-0
`;

const Picker = tiwi.view`
  flex
  flex-row
`;

//
// Component.
//

export const ReportDay: FC<ReportDayProps> = props => {
  const { folder, day, areas, layout, now, offset, taskLinks, testID } = props;
  const { reports } = useReport(folder, day);
  const [picked, setPicked] = useState<string | undefined>(undefined);
  // Every area of the board, in its order, with its report or none; then a report from an area
  // the board does not list, by its id.
  const sections = [
    ...areas.map((a) => ({ id: a.aid, name: a.name, coordinator: a.coordinator, report: reports.find((r) => r.area === a.aid) })),
    ...reports.filter((r) => !areas.some((a) => a.aid === r.area)).map((r) => ({ id: r.area, name: r.area, coordinator: undefined, report: r })),
  ];
  const reportCount = plural(reports.length, { one: "# report", other: "# reports" });
  const missing = sections.filter((s) => !s.report).map((s) => s.name).join(", ");
  const shown = layout === "picker" ? sections.filter((s) => s.id === (picked ?? sections.find((x) => x.report)?.id)) : sections;
  const title = dayTitle(day, now, offset);
  return (
    <Pane role="none" testID={testID}>
      <Head role="none">
        <Title role="heading" testID={`${testID}-title`}>{title}</Title>
        <Summary testID={`${testID}-summary`}>
          {missing ? <Tr>{reportCount} · none from {missing}</Tr> : <Tr>{reportCount}, one from each area</Tr>}
        </Summary>
      </Head>
      {layout === "picker" ? (
        <Picker role="none">
          <SegmentedControl label={t`Area`} value={shown[0]?.id} options={sections.map((s) => ({ value: s.id, label: s.name }))}
            onChange={setPicked} testID={`${testID}-areas`} />
        </Picker>
      ) : null}
      {shown.map((s) => (
        <Fragment key={s.id}>
          <Separator role="none" />
          <ReportSection name={s.name} coordinator={s.report?.coordinator ?? s.coordinator} body={s.report?.body} problem={s.report?.problem ?? undefined}
            taskLinks={taskLinks} testID={`${testID}-${s.id}`} />
        </Fragment>
      ))}
    </Pane>
  );
};
