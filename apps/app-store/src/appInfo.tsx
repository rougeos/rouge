import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { formatDate, formatSize, plural, t } from "@rouge-kit/intl";
import { categories } from "./categories.ts";
import type { Listing } from "./useMarket.ts";

//
// Props.
//

interface AppInfoProps {
  readonly app: Listing;
  /** What came with it is no longer told apart from what other apps use. */
  readonly isInstalled: boolean;
}

//
// Component.
//

/** A calendar day: a time zone could move it to the day before. */
const day = (date: string) => formatDate(new Date(date), { month: "short", day: "numeric", year: "numeric" }, "UTC");

/** What is known of the app, a line each: what the source does not say has none. */
export const AppInfo: FC<AppInfoProps> = props => {
  const { app, isInstalled } = props;
  const { details, license, size, version } = app;
  const updated = details?.releases?.[0]?.date;
  const languages = details?.languages;
  const own = size !== undefined && formatSize(size * 1_000_000);
  const shared = !isInstalled && details?.sharedSize && formatSize(details.sharedSize * 1_000_000);

  return (
    <Section title={t`App Info`} testID="app-info">
      {own && <SectionRow label={t`Size`} value={shared ? t`${own}\n+ ${shared} shared` : own} testID="app-size" />}
      {version && <SectionRow label={t`Version`} value={version} />}
      {updated && <SectionRow label={t`Updated`} value={day(updated)} />}
      <SectionRow label={t`Category`} value={categories[app.category]!.label} />
      {languages !== undefined && <SectionRow label={t`Languages`} value={t`${plural(languages, { other: "#" })}`} />}
      {license && <SectionRow label={t`License`} value={license} />}
      {details?.source && <SectionRow label={t`Source`} value={details.source} />}
      {details?.testedOn && <SectionRow label={t`Last Tested`} value={day(details.testedOn)} />}
    </Section>
  );
};
