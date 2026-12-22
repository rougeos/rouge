// The items in order, for both lists of the window (oneRender.tsx): two readers of this one
// controller share one live query.
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

export interface Item {
  readonly id: number;
  readonly name: string;
}

export const useItems = controller(function useItems(): readonly Item[] {
  return useLiveQuery<Item>("SELECT id, name FROM items ORDER BY id", [], ["items"]);
});
