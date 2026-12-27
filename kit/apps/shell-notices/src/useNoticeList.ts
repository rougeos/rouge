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
  /** Those the person cleared in the last day, grouped the same way, the latest cleared first. */
  readonly cleared: readonly (readonly NoticeView[])[];
  /** Removes cleared ones for good. */
  readonly remove: (ids: readonly number[]) => void;
  /** T2072's design round alone: where the way to the cleared ones is. One goes once the owner
   *  has chosen. */
  readonly wayIn: "end" | "heading";
}

//
// Constants.
//

const NONE: readonly (readonly NoticeView[])[] = [];
const ignore = () => undefined;

//
// Controller.
//

export const useNoticeList = controller(function useNoticeList(): NoticeListController {
  // Before the first query: it opens the table.
  void startNotices();
  const views = useNoticeViews();
  const groups = useMemo(() => groupsOf(views), [views]);
  // T2072's design round: nothing keeps cleared ones yet, so there are none here.
  return { groups, cleared: NONE, remove: ignore, wayIn: "end", ...useNoticeActions() };
});
