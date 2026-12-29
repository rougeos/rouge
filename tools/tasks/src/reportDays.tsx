// The days of the coordinators' reports, in the list's column of the Reports section: newest
// first, a row each, the day as a person reads it over the areas that wrote a report that day, in
// the board's order of areas (reports/README.md). One day is selected; Up and Down move it. The
// component library's list, with a subtitle.
import { List } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useMemo, type FC } from "react";
import { t } from "@rouge-kit/intl";
import { dayTitle } from "./format.ts";
import type { AreaRow } from "./store.ts";
import type { ReportDay } from "./useReports.ts";

//
// Props.
//

interface ReportDaysProps {
  /** Newest first. */
  readonly days: readonly ReportDay[];
  /** The board's areas, in its order. */
  readonly areas: readonly AreaRow[];
  /** The day shown, `2026-12-21`. */
  readonly selected: string | undefined;
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
  readonly onSelect: (day: string) => void;
}

//
// Style.
//

const Days = tiwi(List)`
  grow
  min-h-0
  w-full
`;

//
// Component.
//

export const ReportDays: FC<ReportDaysProps> = props => {
  const { days, areas, selected, now, offset, testID, onSelect } = props;
  const items = useMemo(() => days.map((d) => {
    // The board's areas first, in its order, then any area the board does not list, by its id.
    const known = areas.filter((a) => d.areas.includes(a.aid)).map((a) => a.name);
    const other = d.areas.filter((id) => !areas.some((a) => a.aid === id)).sort();
    return { id: d.day, title: dayTitle(d.day, now, offset), subtitle: [...known, ...other].join(" · ") };
  }), [days, areas, now, offset]);
  return (
    <Days
      label={t`Days`}
      items={items}
      selected={selected ? [selected] : []}
      emptyText={t`No Reports`}
      shouldBounce
      testID={testID}
      onSelectionChange={(ids) => {
        if (ids[0]) {
          onSelect(ids[0]);
        }
      }}
    />
  );
};
