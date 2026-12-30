import {createLink} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import type {RfdMeta} from "../lib/rfds";
import {RfdStatusBadge} from "./rfdStatusBadge";

//
// Props.
//

interface RfdRowProps {
  readonly rfd: RfdMeta;
}

//
// Style.
//

const RowItem = tiwi.li`
  border-line-0
  border-b
  last:border-b-0
`;

const RowAnchor = tiwi.a`
  group
  hover:bg-fill-1
  focus-visible:ring-focus-ring
  flex
  flex-col
  gap-2.5
  px-4
  py-4
  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
  focus-visible:ring-inset

  sm:px-5
  md:flex-row
  md:items-start
  md:gap-5
`;

const RowLink = createLink(RowAnchor);

const MobileMetaBar = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  md:hidden
`;

const IdCluster = tiwi.div`
  flex
  items-center
  gap-2.5
`;

const DesktopIdColumn = tiwi.span`
  text-code-sm
  text-secondary-solid
  group-hover:text-primary
  hidden
  w-14
  shrink-0
  pt-0.5
  font-mono
  font-medium
  tabular-nums
  transition-colors
  md:inline-block
`;

const MobileId = tiwi.span`
  text-code-sm
  text-secondary-solid
  font-mono
  font-medium
  tabular-nums
`;

const MainColumn = tiwi.div`
  min-w-0
  flex-1
  space-y-1.5
`;

const Title = tiwi.h2`
  text-primary
  text-sm
  leading-snug
  font-medium
  sm:text-base
`;

const Summary = tiwi.p`
  text-secondary
  line-clamp-2
  text-xs
  leading-relaxed
  sm:text-sm
`;

const SubMeta = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-3
  gap-y-1
  pt-0.5
`;

const CategoryLabel = tiwi.span`
  text-secondary-solid
  text-xs
`;

const DesktopEndColumn = tiwi.div`
  hidden
  shrink-0
  flex-col
  items-end
  gap-1.5
  pt-0.5
  md:flex
`;

const DateText = tiwi.time`
  text-code-xs
  text-secondary-solid
  font-mono
  tabular-nums
`;

//
// Component.
//

export const RfdRow: FC<RfdRowProps> = props => {
  const {rfd} = props;

  return (
    <RowItem>
      <RowLink to="/rfds/$id" params={{id: rfd.id}}>
        <MobileMetaBar>
          <IdCluster>
            <MobileId>{rfd.id}</MobileId>
            <RfdStatusBadge status={rfd.status} />
          </IdCluster>
          <DateText dateTime={rfd.date}>{rfd.date}</DateText>
        </MobileMetaBar>

        <DesktopIdColumn>{rfd.id}</DesktopIdColumn>

        <MainColumn>
          <Title>{rfd.title}</Title>
          {rfd.summary.length > 0 ? (
            <Summary>{rfd.summary}</Summary>
          ) : undefined}
          <SubMeta>
            <CategoryLabel>{rfd.category}</CategoryLabel>
          </SubMeta>
        </MainColumn>

        <DesktopEndColumn>
          <RfdStatusBadge status={rfd.status} />
          <DateText dateTime={rfd.date}>{rfd.date}</DateText>
        </DesktopEndColumn>
      </RowLink>
    </RowItem>
  );
};
