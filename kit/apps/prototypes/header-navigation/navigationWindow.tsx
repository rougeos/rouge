// A Settings-like window for the header navigation's options (T545), laid out as the Settings
// design is (T372): the unified layout, a sidebar of areas 236 pt wide with the search field at
// its top just under the window's lights, and the content's card at full height (owner, T372:
// "Content should be full height, like the messages app."), drawn over the bar's place so that
// its header sits on the lights' line. The header is one of four patterns (`pattern`); every
// other part of the window is the same for all four, so they can be compared on the same pages.
//
// What happens on a page change: the content is the new page's at once, from its top (no
// entrance animation, D63, components' rule 36), and the title takes the old one's place with the
// blur cross-fade (CrossFade, D214). Back and Forward are commands (commands.ts): Command-[ and
// Command-], the Go menu, the header's buttons. While a search shows its results, Back leaves
// them for the page that was showing. An area chosen in the sidebar shows that area's own page.
//
// Where the place lives: in the entry's database (usePagePlace.ts), one row a window, as an app
// would keep it so that the window reopens on the same page (D501).
import { useMemo, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { barMetrics, SearchField, Sidebar, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { PAGE_KEYMAP, PAGE_MENUS } from "./commands.ts";
import { AREAS, PAGES, pathOf, searchPages } from "./pages.ts";
import { usePagePlace, type PagePath } from "./usePagePlace.ts";
import { BackHeader } from "./backHeader.tsx";
import { HistoryHeader } from "./historyHeader.tsx";
import { PageBody } from "./pageBody.tsx";
import { PageCommands } from "./pageCommands.tsx";
import type { HeaderPlacement } from "./pageHeaderBar.tsx";
import { ParentHeader } from "./parentHeader.tsx";
import { PathHeader } from "./pathHeader.tsx";
import { SearchResults } from "./searchResults.tsx";

//
// Types.
//

/** The four patterns put to the owner: Back alone and the title (A), Back and Forward joined and
 *  the title (B), the path of crumbs (C), Back named after the parent with the title centered (D). */
export type HeaderPattern = "back" | "history" | "path" | "parent";

//
// Constants.
//

const SECTIONS: SidebarSection[] = [
  { id: "areas", items: AREAS.map((a) => ({ id: a.id, label: a.title, icon: a.icon })) },
];

//
// Props.
//

interface NavigationWindowProps {
  readonly pattern: HeaderPattern;
  /** Where the header's controls start: the card's edge, or the content column's. */
  readonly placement: HeaderPlacement;
  /** The window's row in the database: two windows with one id show one place. */
  readonly windowId: string;
  /** Where a window with no row yet starts. */
  readonly start: PagePath;
  readonly width: number;
  readonly height: number;
  /** The first page opens scrolled to its end, to show the header over content. */
  readonly isInitiallyAtEnd?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi.view`
  flex
  flex-col
  w-[236px]
  shrink-0
  h-full
  gap-1
`;

const SearchBox = tiwi.view`
  shrink-0
  px-2.5
  pt-0.5
  pb-2
`;

// The content's column, drawn over the bar's place (a negative top margin of the bar's height,
// set in the component) so that the card starts at the toolbar inset below the window's top.
const FullHeight = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  pt-2
`;

const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

//
// Component.
//

export const NavigationWindow: FC<NavigationWindowProps> = props => {
  const { pattern, placement, windowId, start, width, height, isInitiallyAtEnd, testID } = props;
  const registry = useCommandRegistry(PAGE_KEYMAP, PAGE_MENUS);
  const place = usePagePlace(windowId, pattern === "history" ? "history" : "parent", start);
  const [query, setQuery] = useState("");
  const [firstPage] = useState(place.path[place.path.length - 1]);
  const results = useMemo(() => searchPages(query), [query]);
  const bar = barMetrics(useMetrics("large").height);

  const isSearching = query.trim() !== "";
  const page = PAGES[place.path[place.path.length - 1] ?? ""] ?? AREAS[0]!;
  const ancestors = isSearching ? [] : place.path.slice(0, -1).flatMap((id) => (PAGES[id] ? [PAGES[id]] : []));
  const title = isSearching ? t.string`Search` : page.title;
  const open = (id: string) => {
    setQuery("");
    place.show(pathOf(id));
  };
  const back = () => {
    if (isSearching) {
      setQuery("");
    } else {
      place.back();
    }
  };

  const header = pattern === "back" ? (
    <BackHeader placement={placement} title={title} testID={`${testID}-header`} />
  ) : pattern === "history" ? (
    <HistoryHeader placement={placement} title={title} testID={`${testID}-header`} />
  ) : pattern === "path" ? (
    <PathHeader placement={placement} ancestors={ancestors} title={title} testID={`${testID}-header`} onAncestor={(depth) => place.show(place.path.slice(0, depth + 1))} />
  ) : (
    <ParentHeader placement={placement} parentTitle={ancestors[ancestors.length - 1]?.title} title={title} testID={`${testID}-header`} />
  );

  return (
    <CommandWindow registry={registry}>
      <PageCommands canGoBack={isSearching || place.canGoBack} canGoForward={!isSearching && place.canGoForward} onBack={back} onForward={place.forward} />
      <WindowFrame title={t`Settings`} width={width} height={height} toolbar={<view role="none" />} layout="unified" testID={testID}>
        <Body role="none">
          <SidePane role="none">
            <SearchBox role="none">
              <SearchField value={query} label={t`Search Settings`} placeholder={t`Search`} size="large" testID={`${testID}-search`} onChange={setQuery} />
            </SearchBox>
            <Sidebar label={t`Areas`} sections={SECTIONS} selected={isSearching ? null : place.path[0] ?? null} testID={`${testID}-areas`}
              onSelect={(id) => { setQuery(""); place.show([id]); }} />
          </SidePane>
          <FullHeight role="none" style={{ mt: -bar.height }}>
            <WindowContent testID={`${testID}-content`}>
              <PageScroll key={isSearching ? "search" : page.id} role="none" initialScroll={isInitiallyAtEnd && page.id === firstPage ? "end" : undefined}
                style={{ pt: 2 * (bar.lightCentre - TOOLBAR_INSET) }} testID={`${testID}-scroll`}>
                {isSearching ? (
                  <SearchResults results={results} testID={`${testID}-results`} onOpen={open} />
                ) : (
                  <PageBody page={page} testID={`${testID}-page`} onOpen={open} />
                )}
              </PageScroll>
              {header}
            </WindowContent>
          </FullHeight>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};
