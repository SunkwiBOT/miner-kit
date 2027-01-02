import { BetsShown } from "../bindings/BetsShown";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";

export enum StrategySort {
  NET = "net",
  ROI = "roi",
  WIN_RATE = "win-rate",
  BETS = "bets",
  DRAWDOWN = "drawdown",
}

export const STRATEGY_SORT_PARAM: TabGroupType<StrategySort> = {
  param: RouteParam.STRATEGY_SORT,
  slugs: {
    [StrategySort.NET]: StrategySort.NET,
    [StrategySort.ROI]: StrategySort.ROI,
    [StrategySort.WIN_RATE]: StrategySort.WIN_RATE,
    [StrategySort.BETS]: StrategySort.BETS,
    [StrategySort.DRAWDOWN]: StrategySort.DRAWDOWN,
  },
};

export enum BetsView {
  SETTINGS = "settings",
  HISTORY = "history",
}

export const BETS_VIEW_PARAM: TabGroupType<BetsView> = {
  param: RouteParam.VIEW,
  slugs: { [BetsView.SETTINGS]: BetsView.SETTINGS, [BetsView.HISTORY]: BetsView.HISTORY },
};

// ! A stake goes by tenths of a percent of the balance.
export const STAKE_DECIMALS = 1;

export enum BetPoints {
  REAL = "real",
  VIRTUAL = "virtual",
}

export const BET_POINTS_PARAM: TabGroupType<BetPoints> = {
  param: RouteParam.POINTS,
  slugs: { [BetPoints.REAL]: BetPoints.REAL, [BetPoints.VIRTUAL]: BetPoints.VIRTUAL },
};

export const BETS_SHOWN_PARAM: TabGroupType<BetsShown> = {
  param: RouteParam.STATUS,
  slugs: {
    [BetsShown.ALL]: "all",
    [BetsShown.WON]: "won",
    [BetsShown.LOST]: "lost",
    [BetsShown.REFUNDED]: "refunded",
    [BetsShown.UNBET]: "unbet",
  },
};

// ! `ALL_BETS`: no choice made in a filter of one strategy or one channel.
export const ALL_BETS = "all";

export const BETS_PAGE_SIZE = 30;
