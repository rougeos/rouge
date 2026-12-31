import type {FC} from "react";
import tiwi from "tiwi";
import {useHelpTranslations} from "../../i18n/messages/help";
import type {RecoveryScreen} from "../../lib/recoveryCodes";

//
// Props.
//

interface CodeSummaryCardProps {
  readonly normalizedCode: string;
  readonly version: string | undefined;
  readonly screen: RecoveryScreen;
}

//
// Style.
//

const Stack = tiwi.div`
  space-y-4
`;

const MetaCard = tiwi.dl`
  border-line-0
  bg-surface-2
  grid
  gap-4
  rounded-2xl
  border
  p-4
  sm:p-5

  ${{
    columns: {
      two: `
        sm:grid-cols-2
      `,
      three: `
        sm:grid-cols-3
      `,
    },
  }}
`;

const MetaItem = tiwi.div`
  min-w-0
  space-y-1
`;

const MetaTerm = tiwi.dt`
  text-secondary
  text-xs
  font-medium
`;

const CodeValue = tiwi.dd`
  text-primary
  font-mono
  text-sm
  font-semibold
  break-all
`;

const ScreenValue = tiwi.dd`
  text-primary
  text-sm
  font-medium
`;

const ReassuranceBox = tiwi.div`
  border-line-1
  bg-surface-2
  flex
  items-start
  gap-3
  rounded-2xl
  border
  p-4
  sm:p-5
`;

const PositiveDot = tiwi.span`
  bg-positive
  mt-1.5
  h-2.5
  w-2.5
  shrink-0
  rounded-full
`;

const ReassuranceText = tiwi.div`
  space-y-1
`;

const ReassuranceHeading = tiwi.p`
  text-primary
  text-sm
  font-semibold
`;

const ReassuranceDetail = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

//
// Component.
//

export const CodeSummaryCard: FC<CodeSummaryCardProps> = props => {
  const {normalizedCode, version, screen} = props;
  const t = useHelpTranslations();

  const screenLabel =
    screen === "installation"
      ? t("help.summary.screen.installation")
      : t("help.summary.screen.cannotStart");

  return (
    <Stack>
      <MetaCard $columns={version !== undefined ? "three" : "two"}>
        <MetaItem>
          <MetaTerm>{t("help.summary.codeLabel")}</MetaTerm>
          <CodeValue>{normalizedCode}</CodeValue>
        </MetaItem>

        {version !== undefined ? (
          <MetaItem>
            <MetaTerm>{t("help.summary.versionLabel")}</MetaTerm>
            <CodeValue>{version}</CodeValue>
          </MetaItem>
        ) : undefined}

        <MetaItem>
          <MetaTerm>{t("help.summary.screenLabel")}</MetaTerm>
          <ScreenValue>{screenLabel}</ScreenValue>
        </MetaItem>
      </MetaCard>

      {screen === "cannot-start" ? (
        <ReassuranceBox>
          <PositiveDot aria-hidden="true" />
          <ReassuranceText>
            <ReassuranceHeading>
              {t("help.reassurance.nothingDeleted")}
            </ReassuranceHeading>
            <ReassuranceDetail>
              {t("help.reassurance.detail")}
            </ReassuranceDetail>
          </ReassuranceText>
        </ReassuranceBox>
      ) : undefined}
    </Stack>
  );
};
