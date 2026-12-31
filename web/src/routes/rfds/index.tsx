import {createFileRoute, useNavigate} from "@tanstack/react-router";
import type {FC} from "react";
import {useMemo, useState} from "react";
import tiwi from "tiwi";
import {BRAND} from "../../brand";
import {Button} from "../../components/button";
import {Eyebrow} from "../../components/eyebrow";
import {RfdCategorySelect} from "../../components/rfdCategorySelect";
import {RfdRow} from "../../components/rfdRow";
import {RfdSearchInput} from "../../components/rfdSearchInput";
import {RfdStatusFilter} from "../../components/rfdStatusFilter";
import {SectionContainer} from "../../components/sectionContainer";
import {DEFAULT_LOCALE, translate, useTranslations} from "../../i18n";
import {useRfdsTranslations} from "../../i18n/messages/rfds";
import {
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_INDEX,
  filterRfds,
  getCategoryCounts,
} from "../../lib/rfds";
import type {RfdStatusFilterValue} from "../../lib/rfds";

//
// Types.
//

interface RfdsSearchParams {
  readonly q?: string;
  readonly status?: RfdStatusFilterValue;
  readonly category?: string;
}

//
// Constants.
//

const STATUS_FILTER_VALUES = new Set<string>([
  "decided",
  "refined",
  "superseded",
  "reversed",
]);

//
// Style.
//

const HeroLayout = tiwi.div`
  flex
  flex-col
  gap-6
  md:flex-row
  md:items-end
  md:justify-between
`;

const HeaderStack = tiwi.div`
  max-w-2xl
  space-y-4
`;

const PageTitle = tiwi.h1`
  text-primary
  text-3xl
  leading-tight
  font-semibold
  sm:text-4xl
`;

const PageLead = tiwi.p`
  text-secondary
  text-base
  leading-relaxed
`;

const StatsBar = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-4
  gap-y-2
  pt-1
`;

const StatItem = tiwi.span`
  text-code-xs
  text-secondary
  inline-flex
  items-center
  gap-1.5
  font-mono
  tabular-nums
`;

const StatDot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full

  ${{
    tone: {
      accent: `
        bg-accent
      `,
      positive: `
        bg-positive
      `,
      warning: `
        bg-warning
      `,
      muted: `
        bg-fill-5
      `,
    },
  }}
`;

const RepoLink = tiwi.a`
  border-line-1
  bg-surface-2
  text-primary
  hover:bg-fill-2
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  shrink-0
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
  sm:min-h-0
  md:self-end
`;

const ArchiveStack = tiwi.div`
  space-y-5
`;

const ControlsCard = tiwi.div`
  border-line-0
  bg-surface-2
  space-y-3
  rounded-2xl
  border
  p-3.5
  sm:p-4
`;

const FilterRow = tiwi.div`
  flex
  flex-col
  gap-3
  lg:flex-row
  lg:items-center
  lg:justify-between
`;

const ResultsBar = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  px-0.5
`;

const ResultsCount = tiwi.p`
  text-code-xs
  text-secondary-solid
  font-mono
  tabular-nums
`;

const ListContainer = tiwi.ul`
  border-line-0
  bg-surface-1
  overflow-hidden
  rounded-2xl
  border
`;

const EmptyCard = tiwi.div`
  border-line-0
  bg-surface-2
  flex
  flex-col
  items-center
  gap-3
  rounded-2xl
  border
  px-6
  py-12
  text-center
`;

const EmptyTitle = tiwi.h2`
  text-primary
  text-base
  font-semibold
`;

const EmptyDescription = tiwi.p`
  text-secondary
  max-w-md
  text-sm
`;

//
// Component.
//

function validateSearch(search: Record<string, unknown>): RfdsSearchParams {
  const rawQuery = typeof search.q === "string" ? search.q : undefined;
  const rawStatus =
    typeof search.status === "string" ? search.status : undefined;
  const rawCategory =
    typeof search.category === "string" ? search.category : undefined;

  const q =
    rawQuery !== undefined && rawQuery.length > 0 ? rawQuery : undefined;
  const status =
    rawStatus !== undefined && STATUS_FILTER_VALUES.has(rawStatus)
      ? (rawStatus as RfdStatusFilterValue)
      : undefined;
  const category =
    rawCategory !== undefined && rawCategory.trim().length > 0
      ? rawCategory.trim()
      : undefined;

  return {q, status, category};
}

const RfdsIndexPage: FC = () => {
  const shared = useTranslations();
  const t = useRfdsTranslations();
  const search = Route.useSearch();
  const navigate = useNavigate({from: Route.fullPath});

  // Keep typing synchronous while the router commits the new URL.
  const [previousQuery, setPreviousQuery] = useState(search.q);
  const [query, setQuery] = useState(search.q ?? "");
  if (search.q !== previousQuery) {
    setPreviousQuery(search.q);
    setQuery(search.q ?? "");
  }

  const categoryCounts = useMemo(() => getCategoryCounts(RFD_INDEX), []);
  const activeStatus: RfdStatusFilterValue = search.status ?? "all";
  const activeCategory =
    search.category !== undefined && RFD_CATEGORIES.includes(search.category)
      ? search.category
      : "";

  const hasActiveFilters =
    query.trim().length > 0 ||
    activeStatus !== "all" ||
    activeCategory.length > 0;

  const filteredRfds = useMemo(
    () =>
      filterRfds(RFD_INDEX, {
        query,
        status: activeStatus,
        category: activeCategory,
      }),
    [query, activeStatus, activeCategory]
  );

  const updateSearch = (next: {
    readonly q?: string;
    readonly status?: RfdStatusFilterValue;
    readonly category?: string;
  }): void => {
    const nextQ = next.q !== undefined ? next.q : query;
    const nextStatus = next.status !== undefined ? next.status : activeStatus;
    const nextCategory =
      next.category !== undefined ? next.category : activeCategory;

    void navigate({
      search: {
        q: nextQ.trim().length > 0 ? nextQ : undefined,
        status: nextStatus !== "all" ? nextStatus : undefined,
        category: nextCategory.length > 0 ? nextCategory : undefined,
      },
      replace: true,
    });
  };

  const handleQueryChange = (nextValue: string): void => {
    setQuery(nextValue);
    updateSearch({q: nextValue});
  };

  const handleStatusChange = (nextStatus: RfdStatusFilterValue): void => {
    updateSearch({status: nextStatus});
  };

  const handleCategoryChange = (nextCategory: string): void => {
    updateSearch({category: nextCategory});
  };

  const handleReset = (): void => {
    setQuery("");
    void navigate({
      search: {},
      replace: true,
    });
  };

  return (
    <>
      <SectionContainer spacing="hero">
        <HeroLayout>
          <HeaderStack>
            <Eyebrow>{t("rfds.eyebrow")}</Eyebrow>
            <PageTitle>{t("rfds.title")}</PageTitle>
            <PageLead>
              {shared("rfds.description", {brand: BRAND.name})}
            </PageLead>

            <StatsBar>
              <StatItem>
                <StatDot $tone="accent" aria-hidden="true" />
                <span>{t("rfds.stats.total", {count: RFD_COUNTS.total})}</span>
              </StatItem>
              <StatItem>
                <StatDot $tone="positive" aria-hidden="true" />
                <span>
                  {t("rfds.stats.decided", {count: RFD_COUNTS.decided})}
                </span>
              </StatItem>
              <StatItem>
                <StatDot $tone="warning" aria-hidden="true" />
                <span>
                  {t("rfds.stats.refined", {count: RFD_COUNTS.refined})}
                </span>
              </StatItem>
              <StatItem>
                <StatDot $tone="muted" aria-hidden="true" />
                <span>
                  {t("rfds.stats.superseded", {count: RFD_COUNTS.superseded})}
                </span>
              </StatItem>
            </StatsBar>
          </HeaderStack>

          <RepoLink
            href={`${BRAND.repoUrl}/tree/main/decisions`}
            target="_blank"
            rel="noreferrer"
          >
            {t("rfds.cta.repo")}
          </RepoLink>
        </HeroLayout>
      </SectionContainer>

      <SectionContainer spacing="compact" hasTopBorder>
        <ArchiveStack>
          <ControlsCard>
            <RfdSearchInput value={query} onChange={handleQueryChange} />

            <FilterRow>
              <RfdStatusFilter
                value={activeStatus}
                counts={RFD_COUNTS}
                onChange={handleStatusChange}
              />

              <RfdCategorySelect
                value={activeCategory}
                categories={RFD_CATEGORIES}
                categoryCounts={categoryCounts}
                totalCount={RFD_COUNTS.total}
                onChange={handleCategoryChange}
              />
            </FilterRow>
          </ControlsCard>

          <ResultsBar>
            <ResultsCount>
              {t("rfds.filter.resultsCount", {
                shown: filteredRfds.length,
                total: RFD_COUNTS.total,
              })}
            </ResultsCount>

            {hasActiveFilters ? (
              <Button intent="ghost" size="small" onClick={handleReset}>
                {t("rfds.filter.reset")}
              </Button>
            ) : undefined}
          </ResultsBar>

          {filteredRfds.length > 0 ? (
            <ListContainer>
              {filteredRfds.map(rfd => (
                <RfdRow key={rfd.id} rfd={rfd} />
              ))}
            </ListContainer>
          ) : (
            <EmptyCard aria-live="polite" aria-atomic="true">
              <EmptyTitle>{t("rfds.empty.title")}</EmptyTitle>
              <EmptyDescription>{t("rfds.empty.description")}</EmptyDescription>
              <Button intent="secondary" size="small" onClick={handleReset}>
                {t("rfds.filter.reset")}
              </Button>
            </EmptyCard>
          )}
        </ArchiveStack>
      </SectionContainer>
    </>
  );
};

export const Route = createFileRoute("/rfds/")({
  validateSearch,
  head: () => {
    const title = BRAND.pageTitle("nav.rfds");
    const description = translate(DEFAULT_LOCALE, "rfds.description", {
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
  component: RfdsIndexPage,
});
