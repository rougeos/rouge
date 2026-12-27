// What the search field found (T545): each page that matches, with the pages that hold it, in one group.
// A result opens its page with its area chosen in the sidebar, however deep it is.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { PAGES, pathOf, type Page } from "./pages.ts";
import { PageGroup } from "./pageGroup.tsx";
import { PageRow } from "./pageRow.tsx";

//
// Props.
//

interface SearchResultsProps {
  readonly results: readonly Page[];
  readonly testID: string;
  readonly onOpen: (id: string) => void;
}

//
// Style.
//

const Where = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Empty = tiwi.text`
  self-center
  pt-10
  text-xs
  text-secondary
`;

//
// Component.
//

export const SearchResults: FC<SearchResultsProps> = props => {
  const { results, testID, onOpen } = props;

  return results.length === 0 ? <Empty role="status"><Tr>No Results</Tr></Empty> : (
    <PageGroup title={undefined} testID={`${testID}-group`}>
      {results.map((page, i) => (
        <PageRow key={page.id} label={page.title} isFirst={i === 0} testID={`${testID}-${page.id}`} onOpen={() => onOpen(page.id)}>
          <Where>{pathOf(page.id).slice(0, -1).map((id) => PAGES[id]?.title ?? id).join(" › ")}</Where>
        </PageRow>
      ))}
    </PageGroup>
  );
};
