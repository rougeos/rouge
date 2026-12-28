// The column's list (noticeList.tsx): the notices by app or kind, and what is done with them.
import { useMemo } from "react";
import { controller } from "@rouge-kit/react";
import type { NoticeView } from "./noticeView.ts";
import { groupsOf } from "./rules.ts";
import { startNotices } from "./start.ts";
import { useNoticeActions, type NoticeActions } from "./useNoticeActions.ts";
import { useNoticeViews } from "./useNoticeViews.ts";

//
// Types.
//

export interface NoticeListController extends NoticeActions {
  /** The newest first in each, and the group with the newest first. */
  readonly groups: readonly (readonly NoticeView[])[];
}

//
// Controller.
//

export const useNoticeList = controller(function useNoticeList(): NoticeListController {
  // Before the first query: it makes the tables.
  void startNotices();
  const views = useNoticeViews();
  const groups = useMemo(() => groupsOf(views), [views]);
  return { groups, ...useNoticeActions() };
});
