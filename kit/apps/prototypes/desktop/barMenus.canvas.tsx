// How the menu bar gives out its room (T606), the owner's design round, third iteration. Settled:
// the bar sits beside a camera housing and is exactly as tall (the owner, 2026-12-26 and
// 2026-12-27). New, from their answer of 2026-12-27: "If we still don't have enough space enough
// when overflowing on the other side, let's have an overflow menu. We also need to design the
// "many" menus case when there's no notch, and its interaction with Now Playing."
// The first entry shows each case at once; in the second one screen works, and a slider makes it
// narrower. The screens, the housing, the apps and the tracks are made up.
import type { FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Preview } from "@rouge-kit/components";
import { BarScreen, type BarHousing, type BarMenuList } from "./barScreen.tsx";
import { BAR_WIDEST, BarTry } from "./barTry.tsx";
import { NOW_PLAYING_TRACKS, type NowPlayingState } from "./nowPlaying.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

interface Case {
  readonly caption: string;
  readonly width: number;
  readonly housing: BarHousing;
  readonly menuList: BarMenuList;
  readonly playback: NowPlayingState;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

const SCREEN = { h: 920 } as const;
const STRIP_H = 46;
const ELAPSED = 72;

const many = (caption: string, width: number, housing: BarHousing = "none", playback: NowPlayingState = "playing"): Case => ({ caption, width, housing, menuList: "many", playback });

const CASES: readonly Case[] = [
  { caption: "A few menus: the song keeps the middle", width: 1480, housing: "none", menuList: "few", playback: "playing" },
  many("Many menus: the song sits beside the status icons", 1480),
  many("Less room: the artwork and the level alone", 1280),
  many("Less still: Wi-Fi, then sound, then the battery give way to it", 1180),
  many("The same screen, paused: the song gives way, and the icons stay", 1180, "none", "paused"),
  many("Too many menus: the last ones go into one more menu", 1000),
  many("With a housing: the menus go on after it, then the icons give way", 1480, "outlined"),
  many("With a housing, too many menus: the same last menu", 1180, "outlined"),
];

const NOTES: readonly string[] = [
  "No menu moves when a song starts, stops or changes. The song takes the room the menus leave: the middle, then beside the status icons, then as its artwork and level alone.",
  "While a song plays, Wi-Fi, sound and the battery give way before the last of it does; the Control Center has all three. Paused, the song gives way first. The clock always stays.",
  "The volume, Caps Lock and the song's panel come out from under the bar, so they never cover a menu's title.",
];

const noop = () => undefined;

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Cell = tiwi(Column)`
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  w-[1480px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Cases: FC = () => (
  <Page>
    {CASES.map(({ caption, width, housing, menuList, playback }, i) => (
      <Cell key={caption}>
        <Label>{`${caption} (${width} points wide)`}</Label>
        <BarScreen
          width={width}
          height={SCREEN.h}
          shownHeight={STRIP_H}
          housing={housing}
          menuList={menuList}
          isLight={false}
          isBarAlone
          openMenu={undefined}
          hold={undefined}
          playback={playback}
          track={NOW_PLAYING_TRACKS[0]}
          elapsed={ELAPSED}
          report={undefined}
          isAnimated={false}
          testID={`bar-case-${i}`}
          onPrevious={noop}
          onPlayPause={noop}
          onNext={noop}
        />
      </Cell>
    ))}
  </Page>
);

//
// Entries.
//

export const EachCase = entry("Menu bar: many menus", () => <Preview><Cases /></Preview>,
  { group: GROUP, size: [BAR_WIDEST + 48, CASES.length * (STRIP_H + 32) + 48], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

// The level moves by itself, so the first-frame check leaves it out.
export const ToTry = entry("Menu bar: many menus (try)", () => (
  <BarTry isLive={!isSnapshot()} isBarAlone={false}>
    {NOTES.map(n => <Note key={n}>{n}</Note>)}
  </BarTry>
),
  { group: GROUP, size: [BAR_WIDEST + 48, 690], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });
