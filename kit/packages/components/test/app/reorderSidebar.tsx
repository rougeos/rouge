// A sidebar whose rows are dragged, or moved by the keys, into another order
// (test/row_reorder_sidebar.py; T2060): a fixed Home (one button lets it move), rows that move (one with children, one a disk that is away) and a second section long enough to
// scroll. One button makes the app give a new order only a little later. The readouts tell the order, the selection and every place the app was asked to move to; the
// buttons change the records a little later, so that they can change while a row is held.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { download, folder, hardDrive, house } from "@rouge-kit/icons";
import { Button, Column, ContextMenu, Row, Sidebar, type MenuEntry, type SidebarItem, type SidebarSection } from "../../src/index.ts";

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

const HOME: SidebarItem = { id: "home", label: "Home", icon: house };

// How long after a press a "soon" button does it.
const SOON_MS = 1500;
// How long a "later" app takes to give the new order.
const LATER_MS = 300;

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
  const [isLater, setIsLater] = useState(false);
  const sections: SidebarSection[] = [
    { id: "favorites", title: "Favorites", items: [...(favorites.some(one => one.id === HOME.id) ? [] : [HOME]), ...favorites] },
    { id: "more", title: "More", items: [...more] },
  ];
  const soon = (act: () => void) => () => { setTimeout(act, SOON_MS); };
  const reset = () => {
    setFavorites(FAVORITES);
    setMore(MORE);
    setSelected("projects");
    setAsked([]);
    setIsLater(false);
  };
  const moveHome = () => setFavorites(all => [{ ...HOME, isMovable: true }, ...all]);
  const add = () => setFavorites(all => [{ id: "inbox", label: "Inbox", icon: folder, isMovable: true }, ...all]);
  const remove = (id: string) => () => setFavorites(all => all.filter(one => one.id !== id));
  const onReorder = (id: string, before: string | null) => {
    setAsked(all => [...all, `${id}>${before ?? "end"}`]);
    const give = () => {
      setFavorites(all => moved(all, id, before));
      setMore(all => moved(all, id, before));
    };
    if (isLater) {
      setTimeout(give, LATER_MS);
    } else {
      give();
    }
  };

  const entries = (rows: readonly string[]): MenuEntry[] => (favorites.some(one => one.id === rows[0]) ? [{ value: "up", label: "Move Up" }] : []);
  const moveUp = (_value: string, rows: readonly string[]) => {
    const at = favorites.findIndex(one => one.id === rows[0]);
    setFavorites(all => moved(all, rows[0]!, favorites[at - 1]?.id ?? null));
  };

  return (
    <Page>
      <Pane>
        <ContextMenu label="Favorite" entries={entries} onAction={moveUp} shouldFill testID="places">
          <Sidebar testID="sb" label="Places" sections={sections} selected={selected} defaultExpanded={["documents"]} onSelect={setSelected} onReorder={onReorder} />
        </ContextMenu>
      </Pane>
      <Out id="order" value={favorites.map(one => one.id).join(" ")} />
      <Out id="more" value={more.slice(0, 3).map(one => one.id).join(" ")} />
      <Out id="selected" value={selected ?? ""} />
      <Out id="asked" value={asked.join(" ")} />
      <Row>
        <Button testID="do-reset" onPress={reset}>Reset</Button>
        <Button testID="soon-add" onPress={soon(add)}>Add</Button>
        <Button testID="soon-gone-held" onPress={soon(remove("downloads"))}>Gone held</Button>
        <Button testID="soon-gone-before" onPress={soon(remove("projects"))}>Gone before</Button>
      </Row>
      <Row>
        <Button testID="home-moves" onPress={moveHome}>Home moves</Button>
        <Button testID="do-later" onPress={() => setIsLater(true)}>Later</Button>
      </Row>
    </Page>
  );
};

render(<Example />);
