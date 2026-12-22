// What the search field found (T545): each page that matches, with the path that holds it, in one
// group. A result opens its page at its place in the tree, so that Back from it goes where that
// page's Back always goes (in the patterns that go to the parent), however deep it is.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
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

const Layout = tiwi(Column)`
  gap-5
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-3
  pb-6
`;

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

  return (
    <Layout role="none" testID={testID}>
      {results.length === 0 ? <Empty role="status"><Tr>No Results</Tr></Empty> : (
        <PageGroup title={undefined} testID={`${testID}-group`}>
          {results.map((page, i) => (
            <PageRow key={page.id} label={page.title} isFirst={i === 0} testID={`${testID}-${page.id}`} onOpen={() => onOpen(page.id)}>
              <Where>{pathOf(page.id).slice(0, -1).map((id) => PAGES[id]?.title ?? id).join(" › ")}</Where>
            </PageRow>
          ))}
        </PageGroup>
      )}
    </Layout>
  );
};
