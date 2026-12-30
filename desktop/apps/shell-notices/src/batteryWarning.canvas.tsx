// The warnings before an empty battery turns the computer off (T2684), as the desktop draws its
// notices, over made-up charges. The nearly empty one has two looks: A, the urgent banner, and B, a
// question in the middle of the screen. On the locked screen: the lock's own canvas.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { BannerList } from "./bannerList.tsx";
import { BatteryDialog } from "./batteryDialog.tsx";
import { noticeView, type NoticeView } from "./noticeView.ts";
import type { BatteryWarning } from "./batteryWarning.ts";
import type { NoticeData } from "./rules.ts";

//
// Constants.
//

const GROUP = "Desktop/Battery Warning";
const NOW = new Date(2026, 0, 15, 12, 0).getTime();

const warning = (kind: BatteryWarning, data: NoticeData): NoticeView => noticeView({
  id: 1, kind, app: "", appKey: "", title: null, body: null, data: JSON.stringify(data), posted: NOW, isSeen: 0,
}, new Map(), new Map(), NOW);

const LOW = () => warning("battery", { percent: 10, minutes: 14, offPercent: 3 });
const LOW_UNTIMED = () => warning("battery", { percent: 10, offPercent: 3 });
const NEARLY_EMPTY = () => warning("batteryOut", { percent: 5, minutes: 4, offPercent: 3 });
const NEARLY_EMPTY_UNTIMED = () => warning("batteryOut", { percent: 5, offPercent: 3 });

//
// Props.
//

interface DesktopProps {
  readonly notice: NoticeView;
}

//
// Style.
//

// A desktop: the bar's black, and the wallpaper under it.
const Screen = tiwi(Column)`
  relative
  w-[720px]
  h-[240px]
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Bar = tiwi.view`
  h-7
  bg-black
`;

const Banners = tiwi.view`
  absolute
  top-7
  end-0
`;

// A film over the whole screen, with no bar: bright where the banner is, dark elsewhere.
const Film = tiwi.view`
  relative
  w-[720px]
  h-[405px]
  overflow-hidden
  bg-linear-to-tr
  from-[#05070a]
  via-[#3b4f63]
  to-[#f2e6cf]
`;

const FilmBanners = tiwi.view`
  absolute
  top-0
  end-0
`;

const Asked = tiwi(Column)`
  relative
  w-[720px]
  h-[420px]
  items-center
  justify-center
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Dimmed = tiwi.view`
  absolute
  inset-0
  bg-scrim
`;

const Surface = tiwi.view`
  relative
  w-[512px]
  h-[360px]
`;

//
// Component.
//

const noop = () => undefined;

const Desktop: FC<DesktopProps> = props => {
  const { notice } = props;

  return (
    <Screen role="none">
      <Bar role="none" />
      <Banners role="none">
        <BannerList banners={[notice]} reached={0} onOpen={noop} onExpire={noop} onClear={noop} />
      </Banners>
    </Screen>
  );
};

//
// Entries.
//

const OPTIONS = { group: GROUP, padding: 0 };

export const Low = entry("Low battery", () => <Desktop notice={LOW()} />, { ...OPTIONS, size: [720, 240] });

export const LowUntimed = entry("Low battery, time not known", () => <Desktop notice={LOW_UNTIMED()} />, { ...OPTIONS, size: [720, 240] });

export const NearlyEmptyBanner = entry("Battery nearly empty, A: a banner", () => <Desktop notice={NEARLY_EMPTY()} />, { ...OPTIONS, size: [720, 240] });

export const NearlyEmptyUntimed = entry("Battery nearly empty, time not known", () => <Desktop notice={NEARLY_EMPTY_UNTIMED()} />, { ...OPTIONS, size: [720, 240] });

export const NearlyEmptyDialog = entry("Battery nearly empty, B: a question in the middle", () => (
  <Preview>
    <Asked role="none">
      <Dimmed role="none" />
      <Surface role="none">
        <BatteryDialog notice={NEARLY_EMPTY()} onClose={noop} />
      </Surface>
    </Asked>
  </Preview>
), { ...OPTIONS, size: [720, 420] });

export const OverFullScreen = entry("Battery nearly empty over a full-screen window", () => (
  <Film role="none">
    <FilmBanners role="none">
      <BannerList banners={[NEARLY_EMPTY()]} reached={0} onOpen={noop} onExpire={noop} onClear={noop} />
    </FilmBanners>
  </Film>
), { ...OPTIONS, size: [720, 405] });
