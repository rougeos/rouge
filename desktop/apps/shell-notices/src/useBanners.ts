// The banners on screen (noticeBanners.tsx): which notices have one now, and what is done with them.
import { useCallback, useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { watchWaitingKey } from "@rouge-kit/shell-feed";
import type { NoticeView } from "./noticeView.ts";
import { startNotices } from "./start.ts";
import { useNoticeActions, type NoticeActions } from "./useNoticeActions.ts";
import { useNoticeViews } from "./useNoticeViews.ts";

//
// Types.
//

export interface BannersController extends NoticeActions {
  /** The newest first. */
  readonly banners: readonly NoticeView[];
  /** Whether their surface is there: while there is a banner, and while the last one leaves. */
  readonly isShown: boolean;
  /** How often the key that goes to what waits has led to them (the compositor's waiting_key.rs). */
  readonly reached: number;
  /** Its time is over, or it was closed: the notice stays in the column. */
  readonly expire: (id: number) => void;
}

//
// Constants.
//

/** How long the surface stays after the last banner, and as large as it was after any: its way out (0.2 s)
 *  and a little. */
export const LEAVING_MS = 300;

//
// Controller.
//

export const useBanners = controller(function useBanners(): BannersController {
  // Before the first query: it makes the tables.
  const started = startNotices();
  const views = useNoticeViews();
  const [ids, setIds] = useState<readonly number[]>([]);
  const [isKept, setIsKept] = useState(false);
  const [reached, setReached] = useState(0);
  useEffect(() => watchWaitingKey(place => {
    if (place === "banner") {
      setReached(times => times + 1);
    }
  }), []);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let isGone = false;
    void started.then(notices => {
      if (!isGone) {
        setIds(notices.banners());
        stop = notices.subscribe(() => setIds(notices.banners()));
      }
    });
    return () => {
      isGone = true;
      stop?.();
    };
  }, [started]);

  const banners = ids.flatMap(id => views.find(view => view.id === id) ?? []);
  const hasBanner = banners.length > 0;
  useEffect(() => {
    if (hasBanner) {
      setIsKept(true);
      return;
    }
    const timer = setTimeout(() => {
      setIsKept(false);
      setReached(0);
    }, LEAVING_MS);
    return () => clearTimeout(timer);
  }, [hasBanner]);

  const expire = useCallback((id: number) => void started.then(notices => notices.expire(id)), [started]);
  return { banners, isShown: hasBanner || isKept, reached, expire, ...useNoticeActions() };
});
