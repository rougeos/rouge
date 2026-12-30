import {Link, createLink} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {useRfdsTranslations} from "../i18n/messages/rfds";
import {getRfdSourceUrl} from "../lib/rfds";
import type {RfdMeta} from "../lib/rfds";
import {RfdArrow} from "./rfdArrow";

//
// Props.
//

interface RfdPaginationProps {
  readonly previous: RfdMeta | undefined;
  readonly next: RfdMeta | undefined;
  readonly fileName: string;
}

//
// Style.
//

const Nav = tiwi.nav`
  space-y-6
`;

const AdjacentGrid = tiwi.div`
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-2
`;

const CardAnchor = tiwi.a`
  border-line-0
  bg-surface-2
  hover:border-line-1
  hover:bg-fill-1
  focus-visible:ring-focus-ring
  flex
  min-w-0
  flex-col
  gap-1
  rounded-xl
  border
  p-4

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none

  ${{
    align: {
      start: `
        items-start
        text-start
      `,
      end: `
        items-start
        text-start
        sm:items-end
        sm:text-end
      `,
    },
  }}
`;

const CardLink = createLink(CardAnchor);

const EmptySlot = tiwi.div`
  hidden
  sm:block
`;

const DirectionLabel = tiwi.span`
  text-secondary-solid
  text-xs
  font-medium
`;

const TargetId = tiwi.span`
  text-code-xs
  text-secondary
  font-mono
  font-medium
  tabular-nums
`;

const TargetTitle = tiwi.span`
  text-primary
  line-clamp-2
  text-sm
  font-medium
`;

const UtilityRow = tiwi.div`
  border-line-0
  flex
  flex-wrap
  items-center
  justify-between
  gap-3
  border-t
  pt-5
`;

const UtilityLink = tiwi(Link)`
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

const UtilityExternalLink = tiwi.a`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  -me-2
  inline-flex
  min-h-10
  items-center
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

//
// Component.
//

export const RfdPagination: FC<RfdPaginationProps> = props => {
  const {previous, next, fileName} = props;
  const t = useRfdsTranslations();

  return (
    <Nav aria-label={t("rfds.detail.paginationNav")}>
      <AdjacentGrid>
        {previous !== undefined ? (
          <CardLink to="/rfds/$id" params={{id: previous.id}} $align="start">
            <DirectionLabel>
              <RfdArrow direction="previous" /> {t("rfds.detail.previous")}
            </DirectionLabel>
            <TargetId>{previous.id}</TargetId>
            <TargetTitle>{previous.title}</TargetTitle>
          </CardLink>
        ) : (
          <EmptySlot />
        )}

        {next !== undefined ? (
          <CardLink to="/rfds/$id" params={{id: next.id}} $align="end">
            <DirectionLabel>
              {t("rfds.detail.next")} <RfdArrow direction="next" />
            </DirectionLabel>
            <TargetId>{next.id}</TargetId>
            <TargetTitle>{next.title}</TargetTitle>
          </CardLink>
        ) : (
          <EmptySlot />
        )}
      </AdjacentGrid>

      <UtilityRow>
        <UtilityLink to="/rfds">
          <RfdArrow direction="previous" />
          <span>{t("rfds.detail.back")}</span>
        </UtilityLink>
        <UtilityExternalLink
          href={getRfdSourceUrl(fileName)}
          target="_blank"
          rel="noreferrer"
        >
          {t("rfds.detail.source")}
        </UtilityExternalLink>
      </UtilityRow>
    </Nav>
  );
};
