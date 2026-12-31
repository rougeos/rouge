import {Link} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../../brand";
import {useLocale} from "../../i18n";
import {useHelpTranslations} from "../../i18n/messages/help";

//
// Props.
//

interface MoreHelpCardProps {
  readonly code: string | undefined;
}

//
// Style.
//

const Stack = tiwi.div`
  space-y-4
`;

const Card = tiwi.div`
  border-line-0
  bg-surface-2
  space-y-4
  rounded-2xl
  border
  p-5
`;

const Heading = tiwi.h2`
  text-primary
  text-base
  font-semibold
`;

const Body = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const LinkRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2.5
`;

const ExternalAction = tiwi.a`
  border-line-1
  bg-surface-1
  text-primary
  hover:bg-fill-2
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  justify-center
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

const InternalAction = tiwi(Link)`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  px-3.5
  py-2.5
  text-sm
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const PrivacyNote = tiwi.p`
  text-secondary
  text-xs
  leading-relaxed
`;

//
// Component.
//

export const MoreHelpCard: FC<MoreHelpCardProps> = props => {
  const {code} = props;
  const {localize} = useLocale();
  const t = useHelpTranslations();

  const guidance =
    code !== undefined
      ? t("help.moreHelp.withCode", {code})
      : t("help.moreHelp.withoutCode");

  return (
    <Stack>
      <Card>
        <Heading>{t("help.moreHelp.title")}</Heading>
        <Body>{guidance}</Body>
        <LinkRow>
          <ExternalAction
            href={`${BRAND.repoUrl}/issues`}
            target="_blank"
            rel="noreferrer"
          >
            {t("help.moreHelp.repoLink")}
          </ExternalAction>
          <InternalAction to={localize("/guide")}>
            {t("help.moreHelp.guideLink")}
          </InternalAction>
        </LinkRow>
      </Card>

      <PrivacyNote>{t("help.privacy.note")}</PrivacyNote>
    </Stack>
  );
};
