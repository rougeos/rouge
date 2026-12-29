// FOR THE COMPARISON ONLY (T2555; the owner, 2026-12-28, T2032): five ways to draw a sidebar's
// section headings, over the same rows, on the unified window's chrome, in light and dark.
// Removed with sidebar-heading.ts when one is chosen.
import { type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { clock, cloud, download, fileText, hardDrive, house, inbox, send, star } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { OnMaterial } from "./material-context.ts";
import { Row } from "./row.tsx";
import { SidebarHeadingContext, type SidebarHeadingLook } from "./sidebar-heading.ts";
import { Sidebar, type SidebarSection } from "./sidebar.tsx";

//
// Constants.
//

const SECTIONS: SidebarSection[] = [
  { id: "favorites", title: "Favorites", items: [
    { id: "home", label: "Home", icon: house },
    { id: "documents", label: "Documents", icon: fileText },
    { id: "downloads", label: "Downloads", icon: download },
  ] },
  { id: "locations", title: "Locations", items: [
    { id: "disk", label: "Atlas 7", icon: hardDrive },
    { id: "cloud", label: "Cloud Drive", icon: cloud },
  ] },
  { id: "mail", title: "Mailboxes", items: [
    { id: "inbox", label: "Inbox", icon: inbox, badge: 128 },
    { id: "starred", label: "Starred", icon: star, badge: 4 },
    { id: "sent", label: "Sent", icon: send },
    { id: "later", label: "Later", icon: clock, badge: 12 },
  ] },
];

// A language without capitals, for option D.
const KOREAN: SidebarSection[] = [
  { id: "favorites", title: "즐겨찾기", items: [
    { id: "home", label: "홈", icon: house },
    { id: "documents", label: "문서", icon: fileText },
  ] },
  { id: "locations", title: "위치", items: [
    { id: "cloud", label: "클라우드 드라이브", icon: cloud },
  ] },
];

const LOOKS: readonly (readonly [SidebarHeadingLook, string])[] = [
  ["today", "A  Today"],
  ["small", "B  Smaller and lighter"],
  ["mac", "C  As on macOS"],
  ["caps", "D  Capitals, set wide"],
  ["room", "E  More room above"],
];

const APPEARANCES = ["light", "dark"] as const;

//
// Props.
//

interface SampleProps {
  readonly look: SidebarHeadingLook;
  readonly name: string;
  readonly sections: SidebarSection[];
  readonly height: number;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Sheet = tiwi(Row)`
  items-start
  gap-3
  p-3
  rounded-xl
  corner-continuous
  bg-chrome
`;

const Sample = tiwi(Column)`
  w-[196px]
  gap-2
`;

const Name = tiwi.text`
  px-4
  text-xs
  font-medium
  text-primary
`;

//
// Component.
//

const HeadingSample: FC<SampleProps> = props => {
  const { look, name, sections, height } = props;

  return (
    <Sample>
      <Name>{name}</Name>
      <Column style={{ h: height }}>
        <SidebarHeadingContext value={look}>
          <Sidebar label={name} sections={sections} defaultSelected="documents" testID={`heading-${look}`} />
        </SidebarHeadingContext>
      </Column>
    </Sample>
  );
};

//
// Entries.
//

export const Headings = entry("Sidebar: section headings (compare)", () => (
  <OnMaterial value>
    <Page>
      {APPEARANCES.map(appearance => (
        <Sheet key={appearance} appearance={appearance}>
          {LOOKS.map(([look, name]) => <HeadingSample key={look} look={look} name={name} sections={SECTIONS} height={350} />)}
        </Sheet>
      ))}
      {APPEARANCES.map(appearance => (
        <Sheet key={appearance} appearance={appearance}>
          <HeadingSample look="today" name="A  in Korean" sections={KOREAN} height={150} />
          <HeadingSample look="caps" name="D  in Korean" sections={KOREAN} height={150} />
        </Sheet>
      ))}
    </Page>
  </OnMaterial>
), { group: "Components/Sidebar", size: "content", background: "sunken" });
