// The notices of the table as they are drawn, newest first, for the two controllers that show them
// (useNoticeList.ts, useBanners.ts).
import { useMemo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { useLocale } from "@rouge-kit/intl";
import { apps, useSystemValue } from "@rouge-kit/system";
import { noticeView, type NoticeView } from "./noticeView.ts";
import type { NoticeRow } from "./rules.ts";

//
// Hook.
//

export const useNoticeViews = (): readonly NoticeView[] => {
  const rows = useLiveQuery<NoticeRow>("SELECT * FROM notices ORDER BY posted DESC, id DESC", [], ["notices"]);
  const installed = useSystemValue(apps.names);
  const { language } = useLocale();
  return useMemo(() => {
    const { names, icons } = installed.kind === "value" ? installed.value : { names: new Map(), icons: new Map() };
    const now = Date.now();
    return rows.map(row => noticeView(row, names, icons, now));
  }, [rows, installed, language]);
};
