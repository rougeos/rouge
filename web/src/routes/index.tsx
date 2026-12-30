import {Link, createFileRoute} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../brand";
import {BentoCard} from "../components/bentoCard";
import {BentoGrid} from "../components/bentoGrid";
import {Eyebrow} from "../components/eyebrow";
import {FeatureGroup, FeatureGroupItem} from "../components/featureGroup";
import {SectionContainer} from "../components/sectionContainer";
import {useLocale} from "../i18n";
import {useHomeTranslations} from "../i18n/messages/home";

//
// Style.
//

const HeroStack = tiwi.div`
  max-w-3xl
  space-y-6
`;

const HeroTitle = tiwi.h1`
  text-primary
  text-3xl
  leading-tight
  font-semibold
  sm:text-5xl
  sm:leading-tight
`;

const HeroTagline = tiwi.p`
  text-secondary
  max-w-2xl
  text-base
  leading-relaxed
  sm:text-xl
  sm:leading-relaxed
`;

const HeroDescription = tiwi.p`
  text-secondary
  max-w-2xl
  text-sm
  leading-relaxed
`;

const Actions = tiwi.div`
  flex
  flex-col
  gap-3
  pt-1
  sm:flex-row
  sm:flex-wrap
  sm:items-center
`;

const PrimaryActionLink = tiwi(Link)`
  bg-inverse
  text-on-inverse
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  px-4
  py-2.5
  text-sm
  font-medium
  transition-opacity
  hover:opacity-85

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const SecondaryActionLink = tiwi(Link)`
  border-line-1
  bg-surface-2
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
  sm:min-h-0
`;

const ExternalActionLink = tiwi.a`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const SectionStack = tiwi.div`
  space-y-8
`;

const SectionIntro = tiwi.div`
  max-w-2xl
  space-y-2
`;

const SectionTitle = tiwi.h2`
  text-primary
  text-2xl
  leading-tight
  font-semibold
  sm:text-3xl
`;

//
// Component.
//

const HomePage: FC = () => {
  const {t: shared, localize} = useLocale();
  const t = useHomeTranslations();

  return (
    <>
      <SectionContainer spacing="hero">
        <HeroStack>
          <Eyebrow hasAccentDot>{shared("brand.statusLabel")}</Eyebrow>
          <HeroTitle>{BRAND.name}</HeroTitle>
          <HeroTagline>{shared("brand.tagline")}</HeroTagline>
          <HeroDescription>{shared("brand.description")}</HeroDescription>
          <Actions>
            <PrimaryActionLink to={localize("/guide")}>
              {t("home.cta.guide")}
            </PrimaryActionLink>
            <SecondaryActionLink to={localize("/rfds")}>
              {t("home.cta.rfds")}
            </SecondaryActionLink>
            <ExternalActionLink
              href={BRAND.repoUrl}
              target="_blank"
              rel="noreferrer"
            >
              {t("home.cta.github")}
            </ExternalActionLink>
          </Actions>
        </HeroStack>
      </SectionContainer>

      <SectionContainer spacing="compact" hasTopBorder>
        <SectionStack>
          <SectionIntro>
            <Eyebrow>{t("home.highlights.eyebrow")}</Eyebrow>
            <SectionTitle>{t("home.highlights.title")}</SectionTitle>
          </SectionIntro>

          <BentoGrid columns="3">
            <BentoCard
              eyebrow={t("home.highlights.card1.eyebrow")}
              title={t("home.highlights.card1.title")}
              description={t("home.highlights.card1.description")}
              surface="raised"
            />
            <BentoCard
              eyebrow={t("home.highlights.card2.eyebrow")}
              title={t("home.highlights.card2.title")}
              description={t("home.highlights.card2.description")}
              surface="well"
            />
            <BentoCard
              eyebrow={t("home.highlights.card3.eyebrow")}
              title={t("home.highlights.card3.title")}
              description={t("home.highlights.card3.description")}
              surface="raised"
            />
          </BentoGrid>
        </SectionStack>
      </SectionContainer>

      <SectionContainer spacing="compact">
        <FeatureGroup
          title={t("home.principles.title")}
          description={t("home.principles.description")}
          columns="3"
          hasTopBorder
        >
          <FeatureGroupItem
            title={t("home.principles.item1.title")}
            meta={t("home.principles.item1.meta")}
            description={t("home.principles.item1.description")}
          />
          <FeatureGroupItem
            title={t("home.principles.item2.title")}
            meta={t("home.principles.item2.meta")}
            description={t("home.principles.item2.description")}
          />
          <FeatureGroupItem
            title={t("home.principles.item3.title")}
            meta={t("home.principles.item3.meta")}
            description={t("home.principles.item3.description")}
          />
        </FeatureGroup>
      </SectionContainer>
    </>
  );
};

export const Route = createFileRoute("/")({
  component: HomePage,
});
