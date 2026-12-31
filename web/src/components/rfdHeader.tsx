import {Link, createLink} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {useRfdsTranslations} from "../i18n/messages/rfds";
import {findRfdById, getRepoFileUrl, getRfdSourceUrl} from "../lib/rfds";
import type {RfdMeta} from "../lib/rfds";
import {RfdArrow} from "./rfdArrow";
import {RfdStatusBadge} from "./rfdStatusBadge";

//
// Props.
//

interface RfdHeaderProps {
  readonly rfd: RfdMeta;
}

interface RelationRowProps {
  readonly label: string;
  readonly ids: readonly string[];
}

//
// Style.
//

const Container = tiwi.header`
  space-y-6
`;

const TopNavRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-3
`;

const BackLink = tiwi(Link)`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  -ms-2
  inline-flex
  min-h-10
  items-center
  gap-1.5
  rounded-lg
  px-2
  py-1.5
  text-xs
  font-medium
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const SourceLink = tiwi.a`
  border-line-1
  bg-surface-2
  text-primary
  hover:bg-fill-2
  focus-visible:ring-focus-ring
  inline-flex
  min-h-10
  items-center
  gap-1.5
  rounded-lg
  border
  px-3
  py-1.5
  text-xs
  font-medium
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const TitleBlock = tiwi.div`
  space-y-3
`;

const IdentityRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2.5
`;

const IdBadge = tiwi.span`
  border-line-1
  bg-surface-2
  text-code-sm
  text-primary
  inline-flex
  items-center
  rounded-md
  border
  px-2
  py-0.5
  font-mono
  font-medium
  tabular-nums
`;

const Title = tiwi.h1`
  text-primary
  text-2xl
  leading-tight
  font-semibold
  sm:text-3xl
  sm:leading-tight
`;

const SupersededBanner = tiwi.div`
  border-notice-line
  bg-notice-fill
  text-notice-text
  flex
  flex-wrap
  items-center
  gap-2
  rounded-xl
  border
  px-4
  py-3
  text-xs
`;

const MetaCard = tiwi.dl`
  border-line-0
  bg-surface-2
  grid
  grid-cols-1
  gap-4
  rounded-2xl
  border
  p-4
  sm:grid-cols-2
  sm:gap-x-6
  sm:gap-y-4
  sm:p-5
`;

const MetaField = tiwi.div`
  min-w-0
  space-y-1

  ${{
    full: `
      sm:col-span-2
    `,
  }}
`;

const MetaLabel = tiwi.dt`
  text-secondary-solid
  text-xs
  font-medium
`;

const MetaValue = tiwi.dd`
  text-primary
  text-sm
`;

const MonoValue = tiwi.dd`
  text-code-sm
  text-primary
  font-mono
  tabular-nums
`;

const CategoryAnchor = tiwi.a`
  text-primary
  decoration-line-2
  hover:decoration-accent
  focus-visible:ring-focus-ring
  inline-flex
  items-center
  rounded-md
  text-sm
  underline
  underline-offset-4

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const CategoryLink = createLink(CategoryAnchor);

const PillList = tiwi.dd`
  flex
  flex-wrap
  gap-1.5
  pt-0.5
`;

const RfdPillAnchor = tiwi.a`
  border-line-1
  bg-surface-1
  text-code-xs
  text-primary
  hover:border-accent
  hover:bg-fill-1
  focus-visible:ring-focus-ring
  inline-flex
  items-center
  rounded-md
  border
  px-2
  py-0.5
  font-mono
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const RfdPillLink = createLink(RfdPillAnchor);

const MissingPill = tiwi.span`
  border-line-0
  bg-fill-1
  text-code-xs
  text-secondary-solid
  inline-flex
  items-center
  rounded-md
  border
  px-2
  py-0.5
  font-mono
`;

const SpecPillLink = tiwi.a`
  border-line-1
  bg-surface-1
  text-code-xs
  text-secondary
  hover:border-line-2
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  max-w-full
  items-center
  rounded-md
  border
  px-2.5
  py-0.5
  font-mono

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const SpecText = tiwi.span`
  truncate
`;

//
// Component.
//

const RelationRow: FC<RelationRowProps> = props => {
  const {label, ids} = props;
  if (ids.length === 0) {
    return undefined;
  }

  return (
    <MetaField $full>
      <MetaLabel>{label}</MetaLabel>
      <PillList>
        {ids.map(targetId => {
          const target = findRfdById(targetId);
          if (target === undefined) {
            return <MissingPill key={targetId}>{targetId}</MissingPill>;
          }
          return (
            <RfdPillLink
              key={targetId}
              to="/rfds/$id"
              params={{id: target.id}}
              title={target.title}
            >
              {target.id}
            </RfdPillLink>
          );
        })}
      </PillList>
    </MetaField>
  );
};

export const RfdHeader: FC<RfdHeaderProps> = props => {
  const {rfd} = props;
  const t = useRfdsTranslations();

  const sourceUrl = getRfdSourceUrl(rfd.fileName);

  return (
    <Container>
      <TopNavRow>
        <BackLink to="/rfds">
          <RfdArrow direction="previous" />
          <span>{t("rfds.detail.back")}</span>
        </BackLink>

        <SourceLink href={sourceUrl} target="_blank" rel="noreferrer">
          {t("rfds.detail.source")}
        </SourceLink>
      </TopNavRow>

      <TitleBlock>
        <IdentityRow>
          <IdBadge>{rfd.id}</IdBadge>
          <RfdStatusBadge status={rfd.status} />
        </IdentityRow>
        <Title>{rfd.title}</Title>
      </TitleBlock>

      {rfd.status === "superseded" ? (
        <SupersededBanner role="note">
          <span>{t("rfds.detail.supersededNotice")}</span>
          {rfd.supersededBy.map(targetId => {
            const target = findRfdById(targetId);
            if (target === undefined) {
              return <MissingPill key={targetId}>{targetId}</MissingPill>;
            }
            return (
              <RfdPillLink
                key={targetId}
                to="/rfds/$id"
                params={{id: target.id}}
                title={target.title}
              >
                {target.id}
              </RfdPillLink>
            );
          })}
        </SupersededBanner>
      ) : undefined}

      <MetaCard aria-label={t("rfds.detail.metaLabel")}>
        <MetaField>
          <MetaLabel>{t("rfds.detail.date")}</MetaLabel>
          <MonoValue>
            <time dateTime={rfd.date}>{rfd.date}</time>
          </MonoValue>
        </MetaField>

        <MetaField>
          <MetaLabel>{t("rfds.detail.category")}</MetaLabel>
          <MetaValue>
            <CategoryLink to="/rfds" search={{category: rfd.category}}>
              {rfd.category}
            </CategoryLink>
          </MetaValue>
        </MetaField>

        {rfd.decidedBy.length > 0 ? (
          <MetaField $full>
            <MetaLabel>{t("rfds.detail.decidedBy")}</MetaLabel>
            <MetaValue>{rfd.decidedBy}</MetaValue>
          </MetaField>
        ) : undefined}

        <RelationRow label={t("rfds.detail.supersedes")} ids={rfd.supersedes} />
        <RelationRow
          label={t("rfds.detail.supersededBy")}
          ids={rfd.supersededBy}
        />
        <RelationRow label={t("rfds.detail.refines")} ids={rfd.refines} />
        <RelationRow label={t("rfds.detail.refinedBy")} ids={rfd.refinedBy} />

        {rfd.specs.length > 0 ? (
          <MetaField $full>
            <MetaLabel>{t("rfds.detail.specs")}</MetaLabel>
            <PillList>
              {rfd.specs.map(spec => (
                <SpecPillLink
                  key={spec}
                  href={getRepoFileUrl(spec)}
                  target="_blank"
                  rel="noreferrer"
                >
                  <SpecText>{spec}</SpecText>
                </SpecPillLink>
              ))}
            </PillList>
          </MetaField>
        ) : undefined}
      </MetaCard>
    </Container>
  );
};
