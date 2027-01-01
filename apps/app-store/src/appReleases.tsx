import { useState, type FC } from "react";
import { Column, Row, Section, SectionPart, SectionRow } from "@rouge-kit/components";
import { formatDate, plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { AppRelease } from "./appDetails.ts";
import { AppText } from "./appText.tsx";

//
// Props.
//

interface AppReleasesProps {
  /** The newest first, and at least one. */
  readonly releases: readonly AppRelease[];
}

//
// Style.
//

const Release = tiwi(Column)`
  gap-2
`;

const Heading = tiwi(Row)`
  justify-between
  gap-controls
`;

const Version = tiwi.text`
  text-xs
  text-primary
  font-semibold
`;

const When = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const AppReleases: FC<AppReleasesProps> = props => {
  const { releases } = props;
  const [isOpen, setOpen] = useState(false);
  const older = releases.length - 1;

  return (
    <Section title={t`Release Notes`} testID="app-releases">
      {releases.slice(0, isOpen ? undefined : 1).map(({ version, date, notes }) => (
        <SectionPart key={version}>
          <Release>
            <Heading>
              <Version>{t`Version ${version}`}</Version>
              {/* A calendar day: a time zone could move it to the day before. */}
              <When>{formatDate(new Date(date), { month: "short", day: "numeric", year: "numeric" }, "UTC")}</When>
            </Heading>
            <AppText text={notes} />
          </Release>
        </SectionPart>
      ))}
      {older > 0 && (
        <SectionRow isAction label={isOpen ? t`${plural(older, { one: "Hide Older Version", other: "Hide Older Versions" })}` : t`${plural(older, { one: "Show Older Version", other: "Show # Older Versions" })}`}
          testID="app-releases-more" onPress={() => setOpen(!isOpen)} />
      )}
    </Section>
  );
};
