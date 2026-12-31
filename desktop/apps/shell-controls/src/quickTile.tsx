// One quick control of the Control Center (controlColumn.tsx; T203, after the owner's "let's design better quick controls for action
// center. Let's maybe take some inspiration from Android for that."; kit/design/notifications.md,
// section 13): a tile that toggles a setting in one press, as Android's quick settings do, in our
// look, on the column's black and in the dark appearance.
//
// A rounded tile 56 pt tall, its icon in a circle at the start, its name and a state line ("Home",
// "Off", "Until 7:00 AM"), and, when it has more to choose, a chevron at its end that is a button
// of its own: it opens the setting's menu under it, the same menu its status item in the bar opens
// (the owner, 2026-12-21: "For the Wifi/Bluetooth/etc menus, we'll just use the same
// dropdowns/popovers that we'll use for the status icons. This way we don't introduce different
// UI.").
//
// On, the tile is filled with the accent and its ink is the accent's; off, it is on fill-2;
// unavailable, it is off and faded, and takes no press; busy (connecting, turning on), it is off
// with an accent ring around it and its state line says what is happening, with no motion. The ring
// takes no room, so that turning busy moves nothing (the owner, 2026-12-22: "Adding the "in
// progress" ring above the control center items shifts their content. That shouldn't be the
// case."). A press changes only the fill (D62: nothing on hover), the toggle's or the chevron's,
// each up to the tile's own edge (T2746); on the accent it is a shade of the accent that the ink
// still reads on.
//
// A tile with no `onToggle` turns nothing on or off and opens nothing: it is its icon and its two
// lines, plain text for assistive technology and no button.
import type { FC, Ref } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode } from "@rouge-kit/react";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { chevronDown } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Icon, Menu, Pressable, Row, type MenuEntry } from "@rouge-kit/components";

//
// Types.
//

export type QuickTileState = "on" | "off" | "unavailable" | "busy";

//
// Props.
//

interface QuickTileProps {
  readonly label: Text;
  /** The state line under the name; read with the name by assistive technology. */
  readonly status: Text;
  readonly icon: IconData;
  /** A filled glyph drawn in place of `icon`: the menu bar's own Wi-Fi and battery (T430), so that
   *  the tiles and the bar show one family. */
  readonly filledIcon?: FilledIcon;
  readonly state: QuickTileState;
  /** The menu's name, when the tile has one ("Wi-Fi Options"): its chevron's accessible name. */
  readonly menuLabel?: Text;
  /** The setting's menu, opened by the chevron. */
  readonly menu?: MenuEntry[];
  /** As Menu's `maxWidth`. */
  readonly menuMaxWidth?: number;
  /** As Menu's `minWidth`. */
  readonly menuMinWidth?: number;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  /** For a press on the toggle that leads to the menu: each new number above 0 opens it. */
  readonly menuOpenRequest?: number;
  /** The tile's toggle, for the focus to go to (the first tile, when the Control Center opens). */
  readonly toggleRef?: Ref<HostNode>;
  /** As wide as one of the column's two tiles, where the row does not share its width out. */
  readonly isFixedWidth?: boolean;
  readonly testID: string;
  readonly onToggle?: () => void;
  readonly onMenu?: (value: string) => void;
  /** The menu has opened or closed. */
  readonly onMenuOpenChange?: (isOpen: boolean) => void;
}

//
// Style.
//

const Tile = tiwi(Row)`
  items-stretch
  min-h-14
  rounded-[18px]
  corner-continuous
  overflow-hidden

  ${{
    width: {
      shared: `
        w-0
        grow
      `,
      fixed: `
        w-[176px]
        shrink-0
      `,
    },
    look: {
      on: `
        bg-accent
        text-accent-ink
      `,
      off: `
        bg-fill-2
        text-primary
      `,
      unavailable: `
        bg-fill-2
        text-primary
        opacity-disabled
      `,
      busy: `
        bg-fill-2
        text-primary
        ring-[1.5px]
        ring-accent
      `,
    },
  }}
`;

// The part of the tile that toggles: everything but the chevron.
const Toggle = tiwi(Pressable)`
  flex
  flex-row
  grow
  shrink
  min-w-0
  items-center
  gap-1.5
  py-1
  ps-2.5
  pe-0.5

  ${{
    look: {
      on: `active:bg-black/12`,
      off: `active:bg-fill-3`,
    },
  }}
`;

const Disc = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-8
  rounded-full

  ${{
    look: {
      on: `bg-black/12`,
      off: `bg-fill-2`,
    },
  }}
`;

const Texts = tiwi(Column)`
  grow
  shrink
  min-w-0
`;

// Two lines where a language needs them: a compound breaks at its soft hyphen, and the tile's row
// grows with it.
const Name = tiwi.text`
  text-xs
  font-semibold
  line-clamp-2
`;

const Status = tiwi.text`
  text-[11px]
  leading-[14px]
  line-clamp-2
  opacity-70
`;

const Chevron = tiwi(Pressable)`
  flex
  items-center
  justify-center
  shrink-0
  w-7
  border-s-hairline

  ${{
    look: {
      on: `
        border-black/15
        active:bg-black/12
        open:bg-black/12
      `,
      off: `
        border-line-1
        active:bg-fill-3
        open:bg-fill-3
      `,
    },
  }}
`;

// Read by assistive technology alone: a tile that is no control is one sentence there. A reader takes
// a text's own words, whatever its label says, and passes over one of a word or two, as the name is.
// What is drawn with no opacity is not told, so it is its ink that is clear.
const Heard = tiwi.text`
  absolute
  size-px
  overflow-hidden
  text-transparent
`;

// What a tile that is no control shows, laid out as a toggle's.
const Fact = tiwi(Row)`
  grow
  min-w-0
  items-center
  gap-1.5
  py-1
  ps-2.5
  pe-2
`;

//
// Component.
//

export const QuickTile: FC<QuickTileProps> = props => {
  const { label, status, icon, filledIcon, state, menuLabel, menu, menuMinWidth, menuMaxWidth, isMenuInitiallyOpen, menuOpenRequest, toggleRef, isFixedWidth, testID, onToggle, onMenu, onMenuOpenChange } = props;
  const isOn = state === "on";
  const isDisabled = state === "unavailable";
  // A toggle's pressed state is told by itself: a line that only says it is not part of the name.
  const isStatusTheState = String(status) === (isOn ? t.string`On` : t.string`Off`);
  if (onToggle === undefined) {
    return (
      <Tile role="none" $look="off" $width={isFixedWidth ? "fixed" : "shared"} testID={testID}>
        <Fact role="none">
          <Disc role="none" $look="off">
            {filledIcon ? <Icon icon={filledIcon} isFilled size={16} /> : <Icon icon={icon} size={16} stroke={1.75} />}
          </Disc>
          <Texts role="none">
            <Name aria-hidden>{label}</Name>
            <Status aria-hidden>{status}</Status>
          </Texts>
          <Heard>{t`${label}, ${status}`}</Heard>
        </Fact>
      </Tile>
    );
  }
  return (
    <Tile role="group" aria-label={label} $look={state} $width={isFixedWidth ? "fixed" : "shared"}>
      <Toggle ref={toggleRef} label={isStatusTheState ? label : t`${label}, ${status}`} isPressed={isOn} isDisabled={isDisabled} testID={testID} $look={isOn ? "on" : "off"} onPress={onToggle}>
        <Disc role="none" $look={isOn ? "on" : "off"}>
          {filledIcon ? <Icon icon={filledIcon} isFilled size={16} /> : <Icon icon={icon} size={16} stroke={1.75} />}
        </Disc>
        <Texts role="none">
          <Name>{label}</Name>
          <Status>{status}</Status>
        </Texts>
      </Toggle>
      {menu && menuLabel && onMenu && !isDisabled ? (
        <Menu
          label={menuLabel}
          entries={menu}
          align="end"
          minWidth={menuMinWidth}
          maxWidth={menuMaxWidth}
          isInitiallyOpen={isMenuInitiallyOpen}
          openRequest={menuOpenRequest}
          testID={`${testID}-detail`}
          trigger={
            <Chevron label={menuLabel} $look={isOn ? "on" : "off"}>
              <Icon icon={chevronDown} size={14} stroke={2} />
            </Chevron>
          }
          onAction={onMenu}
          onOpenChange={onMenuOpenChange}
        />
      ) : null}
    </Tile>
  );
};
