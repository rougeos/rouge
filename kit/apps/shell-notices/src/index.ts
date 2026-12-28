// The desktop's own notices (T1781): the part that shows their banners, their list for the column,
// and what the column's tile and the clock ask. Importing it starts nothing: the tables are made and
// the sources watched when a part first asks (start.ts).
export { NoticeBanners } from "./noticeBanners.tsx";
export { NoticeList } from "./noticeList.tsx";
export { useDoNotDisturb, type DoNotDisturbController } from "./useDoNotDisturb.ts";
export { useHasNewNotices } from "./useHasNewNotices.ts";
export { useBanners, type BannersController } from "./useBanners.ts";
export { useNoticeList, type NoticeListController } from "./useNoticeList.ts";
export { tellJoinFailed } from "./start.ts";
export type { NoticeView } from "./noticeView.ts";
