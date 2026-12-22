// How many items there are, for the window's count (oneRender.tsx).
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

export const useItemCount = controller(function useItemCount(): number {
  return useLiveQuery<{ n: number }>("SELECT count(*) AS n FROM items", [], ["items"])[0]?.n ?? 0;
});
