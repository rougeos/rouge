// A Settings-like window for the header navigation's design round (T545): the unified layout, a sidebar of
// areas 236 pt wide, and the page in a content panel that starts under the window's toolbar, which is the
// page's header (toolbarHeader.tsx): Back and Forward, the title, two example buttons and the search field.
//
// What happens on a page change: the content is the new page's at once, from its top (no entrance
// animation, D63, components' rule 36), and the title takes the old one's place with the blur cross-fade.
// Back and Forward are the library's standard commands (commands.ts): Command-[ and Command-], the mouse's
// two buttons, the Go menu, the header's buttons. While a search shows its results, Back leaves them for
// the page that was showing. An area chosen in the sidebar shows that area's own page.
//
// Where the place lives: in the entry's database (usePagePlace.ts), one row a window, as an app would keep
// it so that the window reopens on the same page (D501).
import { useMemo, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, Sidebar, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { circleQuestionMark, ellipsis } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { PAGE_KEYMAP, PAGE_MENUS } from "./commands.ts";
import type { HeaderSpacing } from "./headerSpacing.ts";
import { NavigationButtons } from "./navigationButtons.tsx";
import { PageBody } from "./pageBody.tsx";
import { PageCommands } from "./pageCommands.tsx";
import { AREAS, PAGES, pathOf, searchPages } from "./pages.ts";
import { SearchResults } from "./searchResults.tsx";
import { ToolbarHeader, type HeaderAction } from "./toolbarHeader.tsx";
import { usePagePlace, type PagePath } from "./usePagePlace.ts";

//
// Constants.
//

/** The buttons at the header's end: examples, they do nothing. */
const ACTIONS: readonly HeaderAction[] = [
  { id: "help", label: t`Help`, icon: circleQuestionMark },
  { id: "more", label: t`More`, icon: ellipsis },
];

const SECTIONS: SidebarSection[] = [
  { id: "areas", items: AREAS.map((a) => ({ id: a.id, label: a.title, icon: a.icon })) },
];

//
// Props.
//

interface NavigationWindowProps {
  readonly spacing: HeaderSpacing;
  /** The window's row in the database: two windows with one id show one place. */
  readonly windowId: string;
  /** The places a window with no row yet has shown; it opens on the last. */
  readonly start: readonly PagePath[];
  readonly width: number;
  readonly height: number;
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
`;

// Its content fades at the panel's top and bottom as it scrolls, as the sidebar's does (owner,
// 2026-12-27: "In the content panel: scrollfade for the content too.").
const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
  scroll-fade
`;

// Its room above and below is set in the component.
const Page = tiwi(Column)`
  gap-5
  w-full
  max-w-[620px]
  self-center
  px-6
`;

//
// Component.
//

export const NavigationWindow: FC<NavigationWindowProps> = props => {
  const { spacing, windowId, start, width, height, testID } = props;
  const registry = useCommandRegistry(PAGE_KEYMAP, PAGE_MENUS);
  const place = usePagePlace(windowId, start);
  const [query, setQuery] = useState("");
  const results = useMemo(() => searchPages(query), [query]);

  const isSearching = query.trim() !== "";
  const page = PAGES[place.path[place.path.length - 1] ?? ""] ?? AREAS[0]!;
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

  return (
    <CommandWindow registry={registry}>
      <PageCommands canGoBack={isSearching || place.canGoBack} canGoForward={!isSearching && place.canGoForward} onBack={back} onForward={place.forward} />
      <WindowFrame title={t`Settings`} width={width} height={height} layout="unified" testID={testID} toolbar={
        <ToolbarHeader title={isSearching ? t.string`Search` : page.title} leading={<NavigationButtons testID={`${testID}-navigation`} />} actions={ACTIONS}
          search={{ label: t.string`Search Settings`, placeholder: t.string`Search`, value: query, onChange: setQuery }} buttonGap={spacing.buttonGap} testID={`${testID}-header`} />
      }>
        <Body role="none">
          <SidePane role="none">
            <Sidebar label={t`Areas`} sections={SECTIONS} selected={isSearching ? null : place.path[0] ?? null} testID={`${testID}-areas`} onSelect={open} />
          </SidePane>
          <WindowContent testID={`${testID}-content`}>
            <PageScroll key={isSearching ? "search" : page.id} role="none" testID={`${testID}-scroll`}>
              <Page role="none" style={{ pt: spacing.panelInset, pb: spacing.panelInset }}>
                {isSearching ? (
                  <SearchResults results={results} testID={`${testID}-results`} onOpen={open} />
                ) : (
                  <PageBody page={page} testID={`${testID}-page`} onOpen={open} />
                )}
              </Page>
            </PageScroll>
          </WindowContent>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};
