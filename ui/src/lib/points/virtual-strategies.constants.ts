import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";

export enum VirtualFigure {
  BALANCE = "balance",
  NET = "net",
  ROI = "roi",
  WIN_RATE = "win-rate",
  DRAWDOWN = "drawdown",
  BETS = "bets",
}

export enum VirtualSort {
  NET = "net",
  ROI = "roi",
  WIN_RATE = "win-rate",
  BETS = "bets",
  DRAWDOWN = "drawdown",
}

export const SORTED_FIGURES: Record<VirtualSort, VirtualFigure> = {
  [VirtualSort.NET]: VirtualFigure.NET,
  [VirtualSort.ROI]: VirtualFigure.ROI,
  [VirtualSort.WIN_RATE]: VirtualFigure.WIN_RATE,
  [VirtualSort.BETS]: VirtualFigure.BETS,
  [VirtualSort.DRAWDOWN]: VirtualFigure.DRAWDOWN,
};

export const VIRTUAL_SORT_PARAM: TabGroupType<VirtualSort> = {
  param: RouteParam.STRATEGY_SORT,
  slugs: {
    [VirtualSort.NET]: VirtualSort.NET,
    [VirtualSort.ROI]: VirtualSort.ROI,
    [VirtualSort.WIN_RATE]: VirtualSort.WIN_RATE,
    [VirtualSort.BETS]: VirtualSort.BETS,
    [VirtualSort.DRAWDOWN]: VirtualSort.DRAWDOWN,
  },
};

// ! The strategy a channel's options open on: a new one, or one it has, by its id.
export type VirtualStartType = { id: string | null };
