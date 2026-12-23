// One quick control (T203, after the owner's "let's design better quick controls for action
// center. Let's maybe take some inspiration from Android for that."; kit/design/notifications.md,
// section 13): a tile that toggles a setting in one press, as Android's quick settings do, in our
// look, on the column's black and in the dark appearance.
//
// - `wide`: a rounded tile 56 pt tall, its icon in a circle at the start, its name and a state
//   line ("Home", "Off", "Until 7:00 AM"), and, when it has more to choose, a chevron at its end
//   that is a button of its own: it opens the setting's menu under it, the same menu its status
//   item in the bar opens (the owner, 2026-12-21: "For the Wifi/Bluetooth/etc menus, we'll just
//   use the same dropdowns/popovers that we'll use for the status icons. This way we don't
//   introduce different UI.").
// - `round`: a 48 pt circle with its name under it, for a setting with nothing more to say.
// - `square`: a 56 pt square, the icon alone (its name is its accessible name), for the second
//   size of a layout with two.
//
// On, the tile is filled with the accent and its ink is the accent's; off, it is on fill-2;
// unavailable, it is off and faded, and takes no press; busy (connecting, turning on), it is off
// with an accent edge and its state line says what is happening, with no motion. Every state
// has the same 1.5 pt edge, clear but for busy, so that turning busy moves nothing (the owner,
// 2026-12-22: "Adding the "in progress" ring above the control center items shifts their
// content. That shouldn't be the case."). A press changes
// only the fill (D62: nothing on hover).
import type { FC, RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode } from "@rouge-kit/react";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { chevronDown } from "@rouge-kit/icons";
import { Column, Icon, Menu, Pressable, Row, type MenuEntry } from "@rouge-kit/components";

//
// Types.
//

export type QuickTileShape = "wide" | "round" | "square";

export type QuickTileState = "on" | "off" | "unavailable" | "busy";

//
// Props.
//

interface QuickTileProps {
  readonly label: string;
  /** The state line under the name (wide tiles); read with the name by assistive technology. */
  readonly status: string;
  readonly icon: IconData;
  /** A filled glyph drawn in place of `icon`: the menu bar's own Wi-Fi and battery (T430), so that
   *  the tiles and the bar show one family. */
  readonly filledIcon?: FilledIcon;
  readonly shape: QuickTileShape;
  readonly state: QuickTileState;
  /** An action, not a setting (Screenshot): it has no on state. */
  readonly isAction?: boolean;
  /** The menu's name, when the tile has one ("Wi-Fi Options"): its chevron's accessible name. */
  readonly menuLabel?: string;
  /** The setting's menu, opened by the chevron (wide tiles). */
  readonly menu?: MenuEntry[];
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  /** The tile's toggle, for the focus to go to (the first tile, when the Control Center opens). */
  readonly toggleRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onToggle: () => void;
  readonly onMenu?: (value: string) => void;
}

//
// Style.
//

const Wide = tiwi(Row)`
  w-0
  grow
  items-stretch
  h-14
  rounded-[18px]
  corner-continuous
  overflow-hidden

  ${{
    look: {
      on: `
        bg-accent
        text-accent-ink
        border-[1.5px]
        border-transparent
      `,
      off: `
        bg-fill-2
        text-primary
        border-[1.5px]
        border-transparent
      `,
      unavailable: `
        bg-fill-2
        text-primary
        opacity-disabled
        border-[1.5px]
        border-transparent
      `,
      busy: `
        bg-fill-2
        text-primary
        border-[1.5px]
        border-accent
      `,
    },
  }}
`;

// The part of a wide tile that toggles: everything but the chevron.
const Toggle = tiwi(Pressable)`
  flex
  flex-row
  grow
  shrink
  min-w-0
  items-center
  gap-1.5
  ps-2
  pe-0.5

  ${{
    look: {
      on: `active:bg-accent-active`,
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

const Name = tiwi.text`
  text-xs
  font-semibold
  truncate
`;

const Status = tiwi.text`
  text-[11px]
  leading-[14px]
  truncate
  opacity-70
`;

const Chevron = tiwi(Pressable)`
  flex
  items-center
  justify-center
  shrink-0
  w-7
  border-l-hairline

  ${{
    look: {
      on: `
        border-black/15
        active:bg-accent-active
      `,
      off: `
        border-line-1
        active:bg-fill-3
      `,
    },
  }}
`;

const RoundBox = tiwi(Column)`
  items-center
  gap-1.5
  w-[60px]
`;

const Circle = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-12
  rounded-full

  ${{
    look: {
      on: `
        bg-accent
        text-accent-ink
        active:bg-accent-active
        border-[1.5px]
        border-transparent
      `,
      off: `
        bg-fill-2
        text-primary
        active:bg-fill-3
        border-[1.5px]
        border-transparent
      `,
      unavailable: `
        bg-fill-2
        text-primary
        opacity-disabled
        border-[1.5px]
        border-transparent
      `,
      busy: `
        bg-fill-2
        text-primary
        border-[1.5px]
        border-accent
      `,
    },
  }}
`;

const Caption = tiwi.text`
  w-[60px]
  text-[11px]
  leading-[13px]
  text-secondary
  text-center
  whitespace-normal
  line-clamp-2
`;

const Square = tiwi(Pressable)`
  flex
  items-center
  justify-center
  h-14
  w-0
  grow
  rounded-[18px]
  corner-continuous

  ${{
    look: {
      on: `
        bg-accent
        text-accent-ink
        active:bg-accent-active
        border-[1.5px]
        border-transparent
      `,
      off: `
        bg-fill-2
        text-primary
        active:bg-fill-3
        border-[1.5px]
        border-transparent
      `,
      unavailable: `
        bg-fill-2
        text-primary
        opacity-disabled
        border-[1.5px]
        border-transparent
      `,
      busy: `
        bg-fill-2
        text-primary
        border-[1.5px]
        border-accent
      `,
    },
  }}
`;

//
// Component.
//

export const QuickTile: FC<QuickTileProps> = props => {
  const { label, status, icon, filledIcon, shape, state, isAction, menuLabel, menu, isMenuInitiallyOpen, toggleRef, testID, onToggle, onMenu } = props;
  const isOn = state === "on";
  const glyph = (size: number) => (filledIcon ? <Icon icon={filledIcon} isFilled size={size} /> : <Icon icon={icon} size={size} stroke={1.75} />);
  const isDisabled = state === "unavailable";
  const name = `${label}, ${status}`;
  const isPressed = isAction ? undefined : isOn;

  if (shape === "round") {
    return (
      <RoundBox role="group" aria-label={label}>
        <Circle ref={toggleRef} label={name} isPressed={isPressed} isDisabled={isDisabled} testID={testID} $look={state} onPress={onToggle}>
          {glyph(20)}
        </Circle>
        <Caption>{label}</Caption>
      </RoundBox>
    );
  }
  if (shape === "square") {
    return (
      <Square ref={toggleRef} label={name} isPressed={isPressed} isDisabled={isDisabled} testID={testID} $look={state} onPress={onToggle}>
        {glyph(20)}
      </Square>
    );
  }
  return (
    <Wide role="group" aria-label={label} $look={state}>
      <Toggle ref={toggleRef} label={name} isPressed={isPressed} isDisabled={isDisabled} testID={testID} $look={isOn ? "on" : "off"} onPress={onToggle}>
        <Disc role="none" $look={isOn ? "on" : "off"}>
          {glyph(16)}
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
          align="start"
          isInitiallyOpen={isMenuInitiallyOpen}
          testID={`${testID}-menu`}
          trigger={
            <Chevron label={menuLabel} testID={`${testID}-detail`} $look={isOn ? "on" : "off"}>
              <Icon icon={chevronDown} size={14} stroke={2} />
            </Chevron>
          }
          onAction={onMenu}
        />
      ) : null}
    </Wide>
  );
};
