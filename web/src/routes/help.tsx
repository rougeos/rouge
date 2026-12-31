import {createFileRoute} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../brand";
import {Eyebrow} from "../components/eyebrow";
import {CodeLookupForm} from "../components/help/codeLookupForm";
import {CodeSummaryCard} from "../components/help/codeSummaryCard";
import {MoreHelpCard} from "../components/help/moreHelpCard";
import {RecoveryStepsList} from "../components/help/recoveryStepsList";
import {ScreenOverviewGrid} from "../components/help/screenOverviewGrid";
import {SectionContainer} from "../components/sectionContainer";
import {DEFAULT_LOCALE, translate} from "../i18n";
import {useHelpTranslations} from "../i18n/messages/help";
import type {HelpKey} from "../i18n/messages/help";
import {
  normalizeSearchCodeParam,
  parseRecoveryCode,
} from "../lib/recoveryCodes";
import type {RecoveryDetail} from "../lib/recoveryCodes";

//
// Types.
//

interface HelpSearchParams {
  readonly code?: string;
}

interface DetailCopyKeys {
  readonly title: HelpKey;
  readonly lead: HelpKey;
  readonly whatHappenedTitle: HelpKey;
  readonly whatHappenedBody: HelpKey;
}

//
// Constants.
//

const DETAIL_COPY: Record<RecoveryDetail, DetailCopyKeys> = {
  "all-tries-exhausted": {
    title: "help.code.a.title",
    lead: "help.code.a.lead",
    whatHappenedTitle: "help.code.a.whatHappenedTitle",
    whatHappenedBody: "help.code.a.whatHappenedBody",
  },
  "emergency-mode": {
    title: "help.code.b.title",
    lead: "help.code.b.lead",
    whatHappenedTitle: "help.code.b.whatHappenedTitle",
    whatHappenedBody: "help.code.b.whatHappenedBody",
  },
  "no-signin-screen": {
    title: "help.code.c.title",
    lead: "help.code.c.lead",
    whatHappenedTitle: "help.code.c.whatHappenedTitle",
    whatHappenedBody: "help.code.c.whatHappenedBody",
  },
  "early-start-failed": {
    title: "help.code.d.title",
    lead: "help.code.d.lead",
    whatHappenedTitle: "help.code.d.whatHappenedTitle",
    whatHappenedBody: "help.code.d.whatHappenedBody",
  },
  "incomplete-installation": {
    title: "help.code.e.title",
    lead: "help.code.e.lead",
    whatHappenedTitle: "help.code.e.whatHappenedTitle",
    whatHappenedBody: "help.code.e.whatHappenedBody",
  },
};

//
// Style.
//

const HeroStack = tiwi.div`
  space-y-5
`;

const HeaderBlock = tiwi.div`
  space-y-3
`;

const PageTitle = tiwi.h1`
  text-primary
  text-2xl
  leading-tight
  font-semibold
  sm:text-3xl
`;

const PageLead = tiwi.p`
  text-secondary
  text-base
  leading-relaxed
`;

const SectionStack = tiwi.div`
  space-y-8
`;

const ExplanationCard = tiwi.div`
  border-line-0
  bg-surface-2
  space-y-2
  rounded-2xl
  border
  p-5
`;

const ExplanationHeading = tiwi.h2`
  text-primary
  text-base
  font-semibold
`;

const ExplanationBody = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const UnknownNotice = tiwi.output`
  border-notice-line
  bg-notice-fill
  block
  space-y-2
  rounded-2xl
  border
  p-4
  sm:p-5
`;

const UnknownBody = tiwi.span`
  text-primary
  block
  text-sm
  leading-relaxed
  break-words
`;

const UnknownNote = tiwi.span`
  text-notice-text
  block
  text-xs
  leading-relaxed
`;

//
// Component.
//

function validateSearch(search: Record<string, unknown>): HelpSearchParams {
  const code = normalizeSearchCodeParam(search.code);
  return code !== undefined ? {code} : {};
}

const HelpPage: FC = () => {
  const t = useHelpTranslations();
  const search = Route.useSearch();
  const parsed = parseRecoveryCode(search.code);

  if (parsed.kind === "known") {
    const copy = DETAIL_COPY[parsed.detail];

    return (
      <>
        <SectionContainer width="narrow" spacing="compact">
          <HeroStack>
            <HeaderBlock>
              <Eyebrow hasAccentDot>{t("help.eyebrow")}</Eyebrow>
              <PageTitle>{t(copy.title)}</PageTitle>
              <PageLead>{t(copy.lead)}</PageLead>
            </HeaderBlock>

            <CodeSummaryCard
              normalizedCode={parsed.normalizedCode}
              version={parsed.version}
              screen={parsed.screen}
            />
          </HeroStack>
        </SectionContainer>

        <SectionContainer width="narrow" spacing="compact" hasTopBorder>
          <SectionStack>
            <RecoveryStepsList screen={parsed.screen} />

            <ExplanationCard>
              <ExplanationHeading>
                {t(copy.whatHappenedTitle)}
              </ExplanationHeading>
              <ExplanationBody>{t(copy.whatHappenedBody)}</ExplanationBody>
            </ExplanationCard>

            <CodeLookupForm
              action={BRAND.helpPath}
              defaultCode={parsed.normalizedCode}
              heading={t("help.form.otherHeading")}
              hasSubmittedCode
            />

            <MoreHelpCard code={parsed.normalizedCode} />
          </SectionStack>
        </SectionContainer>
      </>
    );
  }

  if (parsed.kind === "unknown") {
    return (
      <>
        <SectionContainer width="narrow" spacing="compact">
          <HeroStack>
            <HeaderBlock>
              <Eyebrow hasAccentDot>{t("help.eyebrow")}</Eyebrow>
              <PageTitle>{t("help.unknown.title")}</PageTitle>
            </HeaderBlock>

            <UnknownNotice>
              <UnknownBody>
                {t("help.unknown.body", {code: parsed.rawCode})}
              </UnknownBody>
              {parsed.isTruncated ? (
                <UnknownNote>{t("help.unknown.truncatedNote")}</UnknownNote>
              ) : undefined}
            </UnknownNotice>

            <CodeLookupForm
              action={BRAND.helpPath}
              defaultCode={parsed.rawCode}
              hasSubmittedCode
            />
          </HeroStack>
        </SectionContainer>

        <SectionContainer width="narrow" spacing="compact" hasTopBorder>
          <SectionStack>
            <ScreenOverviewGrid
              heading={t("help.unknown.generalHeading")}
              helpPath={BRAND.helpPath}
            />
            <MoreHelpCard code={undefined} />
          </SectionStack>
        </SectionContainer>
      </>
    );
  }

  return (
    <>
      <SectionContainer width="narrow" spacing="compact">
        <HeroStack>
          <HeaderBlock>
            <Eyebrow hasAccentDot>{t("help.eyebrow")}</Eyebrow>
            <PageTitle>{t("help.empty.title")}</PageTitle>
            <PageLead>{t("help.empty.lead")}</PageLead>
          </HeaderBlock>

          <CodeLookupForm action={BRAND.helpPath} defaultCode="" />
        </HeroStack>
      </SectionContainer>

      <SectionContainer width="narrow" spacing="compact" hasTopBorder>
        <SectionStack>
          <ScreenOverviewGrid
            heading={t("help.empty.screensHeading")}
            helpPath={BRAND.helpPath}
          />
          <MoreHelpCard code={undefined} />
        </SectionStack>
      </SectionContainer>
    </>
  );
};

export const Route = createFileRoute("/help")({
  validateSearch,
  head: () => {
    const title = BRAND.pageTitle("nav.help");
    const description = translate(DEFAULT_LOCALE, "help.meta.description", {
      brand: BRAND.name,
    });
    return {
      meta: [
        {title},
        {name: "description", content: description},
        {property: "og:title", content: title},
        {property: "og:description", content: description},
      ],
    };
  },
  component: HelpPage,
});
