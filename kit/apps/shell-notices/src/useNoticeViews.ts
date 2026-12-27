// The notices of the table as they are drawn, newest first, for the two controllers that show them
// (useNoticeList.ts, useBanners.ts).
import { useMemo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { useLocale } from "@rouge-kit/intl";
import { apps, useSystemValue } from "@rouge-kit/system";
import { noticeView, type NoticeView } from "./noticeView.ts";
import type { NoticeKind, NoticeRow } from "./rules.ts";

//
// Hook.
//

export const useNoticeViews = (): readonly NoticeView[] => {
  // A row with no kind is an app's own, which nothing writes yet.
  const rows = useLiveQuery<NoticeRow & { readonly kind: NoticeKind }>("SELECT * FROM notices WHERE kind IS NOT NULL ORDER BY posted DESC, id DESC", [], ["notices"]);
  const installed = useSystemValue(apps.names);
  const { language } = useLocale();
  return useMemo(() => {
    const { names, icons } = installed.kind === "value" ? installed.value : { names: new Map(), icons: new Map() };
    const now = Date.now();
    return rows.map(row => noticeView(row, names, icons, now));
  }, [rows, installed, language]);
};
