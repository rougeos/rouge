// A sidebar whose rows are dragged into another order (test/row_reorder_sidebar.py; T2060): a fixed
// Home, rows that move (one with children, one a disk that is away) and a second section long enough to
// scroll. The readouts tell the order, the selection and every place the app was asked to move to.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { download, folder, hardDrive, house } from "@rouge-kit/icons";
import { Column, Sidebar, type SidebarItem, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const FAVORITES: readonly SidebarItem[] = [
  { id: "documents", label: "Documents", icon: folder, isMovable: true, children: [{ id: "invoices", label: "Invoices", icon: folder }, { id: "letters", label: "Letters", icon: folder }] },
  { id: "projects", label: "Projects", icon: folder, isMovable: true },
  { id: "downloads", label: "Downloads", icon: download, isMovable: true },
  { id: "backup", label: "Backup", icon: hardDrive, isMovable: true, isOpenable: false, badge: "Away" },
];
const MORE: readonly SidebarItem[] = Array.from({ length: 30 }, (_, i) => ({ id: `m${i}`, label: `More ${i}`, icon: folder, isMovable: true }));

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi(Column)`
  w-[260px]
  h-[330px]
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Readout>;
};

const moved = (items: readonly SidebarItem[], id: string, before: string | null): readonly SidebarItem[] => {
  const item = items.find(one => one.id === id);
  if (!item) {
    return items;
  }
  const rest = items.filter(one => one.id !== id);
  const at = before === null ? rest.length : rest.findIndex(one => one.id === before);

  return [...rest.slice(0, at), item, ...rest.slice(at)];
};

const Example: FC = () => {
  const [favorites, setFavorites] = useState(FAVORITES);
  const [more, setMore] = useState(MORE);
  const [selected, setSelected] = useState<string | null>("projects");
  const [asked, setAsked] = useState<readonly string[]>([]);
  const sections: SidebarSection[] = [
    { id: "favorites", title: "Favorites", items: [{ id: "home", label: "Home", icon: house }, ...favorites] },
    { id: "more", title: "More", items: [...more] },
  ];
  const onReorder = (id: string, before: string | null) => {
    setAsked(all => [...all, `${id}>${before ?? "end"}`]);
    setFavorites(all => moved(all, id, before));
    setMore(all => moved(all, id, before));
  };

  return (
    <Page>
      <Pane>
        <Sidebar testID="sb" label="Places" sections={sections} selected={selected} defaultExpanded={["documents"]} onSelect={setSelected} onReorder={onReorder} reorderDrawing={process.env.DRAWING === "room" ? "room" : "line"} />
      </Pane>
      <Out id="order" value={favorites.map(one => one.id).join(" ")} />
      <Out id="more" value={more.slice(0, 3).map(one => one.id).join(" ")} />
      <Out id="selected" value={selected ?? ""} />
      <Out id="asked" value={asked.join(" ")} />
    </Page>
  );
};

render(<Example />);
