import type {FC} from "react";
import tiwi from "tiwi";
import {useHelpTranslations} from "../../i18n/messages/help";

//
// Props.
//

interface ScreenOverviewGridProps {
  readonly heading: string;
  readonly helpPath: string;
}

//
// Style.
//

const Wrapper = tiwi.div`
  space-y-4
`;

const Heading = tiwi.h2`
  text-primary
  text-xl
  font-semibold
`;

const Grid = tiwi.div`
  grid
  gap-4
  sm:grid-cols-2
`;

const ScreenCard = tiwi.article`
  border-line-0
  bg-surface-2
  flex
  flex-col
  justify-between
  gap-4
  rounded-2xl
  border
  p-5
`;

const CardContent = tiwi.div`
  space-y-2.5
`;

const ScreenTitle = tiwi.h3`
  text-primary
  text-base
  font-semibold
`;

const ScreenDescription = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const ActionLink = tiwi.a`
  border-line-1
  bg-surface-1
  text-primary
  hover:bg-fill-2
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  justify-center
  self-start
  rounded-lg
  border
  px-4
  py-2.5
  text-sm
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

//
// Component.
//

export const ScreenOverviewGrid: FC<ScreenOverviewGridProps> = props => {
  const {heading, helpPath} = props;
  const t = useHelpTranslations();

  return (
    <Wrapper>
      <Heading>{heading}</Heading>

      <Grid>
        <ScreenCard>
          <CardContent>
            <ScreenTitle>{t("help.summary.screen.cannotStart")}</ScreenTitle>
            <ScreenDescription>
              {t("help.empty.cannotStartSummary")}
            </ScreenDescription>
          </CardContent>

          <ActionLink href={`${helpPath}?code=A`}>
            {t("help.empty.cannotStartLink")}
          </ActionLink>
        </ScreenCard>

        <ScreenCard>
          <CardContent>
            <ScreenTitle>{t("help.summary.screen.installation")}</ScreenTitle>
            <ScreenDescription>
              {t("help.empty.installationSummary")}
            </ScreenDescription>
          </CardContent>

          <ActionLink href={`${helpPath}?code=E`}>
            {t("help.empty.installationLink")}
          </ActionLink>
        </ScreenCard>
      </Grid>
    </Wrapper>
  );
};
