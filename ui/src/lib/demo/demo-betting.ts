import { BetsShown } from "../bindings/BetsShown";
import { BetState } from "../bindings/BetState";
import type { BetLossType } from "../bindings/BetLossType";
import type { BetsExportQueryType } from "../bindings/BetsExportQueryType";
import type { BetsExportResponseType } from "../bindings/BetsExportResponseType";
import type { BetStrategyType } from "../bindings/BetStrategyType";
import { BetTiming } from "../bindings/BetTiming";
import type { ChannelPointsSettingsType } from "../bindings/ChannelPointsSettingsType";
import { ExportFormat } from "../bindings/ExportFormat";
import type { NoBetType } from "../bindings/NoBetType";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import { PredictionSkip } from "../bindings/PredictionSkip";
import type { SkipTotalType } from "../bindings/SkipTotalType";
import { RuleShare } from "../bindings/RuleShare";
import { Strategy } from "../bindings/Strategy";
import type { StrategyBetType } from "../bindings/StrategyBetType";
import type { StrategyHistoryQueryType } from "../bindings/StrategyHistoryQueryType";
import type { StrategyHistoryResponseType } from "../bindings/StrategyHistoryResponseType";
import type { StrategyResultType } from "../bindings/StrategyResultType";
import { activeValue } from "../accounts/predictions.utils";
import { newestFirst, realStrategyOf } from "../points/strategies";
import { DAY_MS, HOUR_MS } from "../time/time.constants";
import { demo, iso } from "./demo-state";

const DEMO_BETS: PredictionSettingsType = {
  enabled: true,
  strategy: Strategy.SMART,
  percentage: 10,
  max_points: 10_000,
  min_points: 10,
  timing: BetTiming.BEFORE_CLOSE,
  delay_seconds: 30,
  timing_percent: 80,
  stealth: false,
  skip_unopposed: true,
  percentage_gap: 5,
  min_bettors: 20,
  min_elapsed_seconds: 60,
  outcome_titles: [],
  title_filters: [],
  rules: [],
};

const LOSS_LIMIT = 8_000;

const LOST = LOSS_LIMIT;

const BALANCE = 100_000;

export enum DemoStrategy {
  CAREFUL = "demo-careful",
  BIG_ODDS = "demo-big-odds",
  MAJORITY = "demo-majority",
  UNDERDOG = "demo-underdog",
}

// ! As the core makes one, before its settings are chosen.
export const demoNewStrategy: BetStrategyType = {
  id: "",
  name: "",
  real: false,
  balance: BALANCE,
  predictions: DEMO_BETS,
};

const STRATEGIES: BetStrategyType[] = [
  {
    id: DemoStrategy.CAREFUL,
    name: "Careful",
    real: true,
    balance: BALANCE,
    predictions: DEMO_BETS,
  },
  {
    id: DemoStrategy.BIG_ODDS,
    name: "Big odds",
    real: true,
    balance: BALANCE,
    predictions: {
      ...DEMO_BETS,
      strategy: Strategy.HIGH_ODDS,
      percentage: 2,
      max_points: 5_000,
      loss_limit: LOSS_LIMIT,
    },
  },
  {
    id: DemoStrategy.MAJORITY,
    name: "Majority",
    real: false,
    balance: BALANCE,
    predictions: { ...DEMO_BETS, strategy: Strategy.MOST_VOTED, percentage: 5, delay_seconds: 20 },
  },
  {
    id: DemoStrategy.UNDERDOG,
    name: "5.00x",
    real: false,
    balance: BALANCE,
    predictions: {
      ...DEMO_BETS,
      strategy: Strategy.RULES,
      timing: BetTiming.WHEN_READY,
      min_odds: 5,
      rules: [
        { when: RuleShare.AT_MOST, share: 10, stake: 0.5, max_points: 5_000, chance: 30 },
        { when: RuleShare.AT_MOST, share: 25, stake: 1, max_points: 10_000 },
      ],
    },
  },
];

export type DemoBetsType = Partial<Record<DemoStrategy, readonly string[]>>;

// ! The strategies a demo account has, then those each of its channels lists.
export const demoStrategies = (bets: DemoBetsType): BetStrategyType[] =>
  STRATEGIES.filter(({ id }) => id in bets);

export const demoStrategiesOf = (bets: DemoBetsType, login: string): string[] =>
  Object.values(DemoStrategy).filter((id) => bets[id]?.includes(login));

const TITLES: [string, string, string][] = [
  ["Do we win this one?", "Yes", "No"],
  ["Top 5 before midnight?", "Yes", "No"],
  ["How many deaths before the boss?", "4 to 9", "0 to 3"],
  ["Is the zone cleared first try?", "No", "Yes"],
  ["More than 10 kills?", "Yes", "No"],
  ["Who wins the duel?", "Blue team", "Red team"],
];

const DEMO_SKIPS: NoBetType[] = [
  { skip: PredictionSkip.CLOSED_BEFORE_BET_TIME },
  { skip: PredictionSkip.TOO_FEW_BETTORS, count: 12, required: 20 },
  { skip: PredictionSkip.CLOSED_BEFORE_BET_TIME },
  { skip: PredictionSkip.NOTHING_TO_WIN },
];

const PLAYED_BETS = 26;
const STEP_HOURS = 7;

type ChannelsType = Pick<ChannelPointsSettingsType, "streamers">;

const restarted = new Set<string>();
const resumed = new Set<string>();

const BETS_START = Date.now();

// ! What wins, and what is paid: made up, the same at every visit.
const betOf = (
  strategy: BetStrategyType,
  place: number,
  channel: string,
  turn: number,
): StrategyBetType => {
  const id = `demo-bet-${place * 10_000 + turn}`;
  const [title, yes, no] = TITLES[(turn + place) % TITLES.length];
  const base = {
    strategy_id: strategy.id,
    prediction_id: id,
    channel,
    at: iso(BETS_START - (turn * STEP_HOURS + 1 + place) * HOUR_MS),
    title,
  };

  if (turn % 7 === 3) {
    return {
      ...base,
      state: BetState.UNBET,
      no_bet: DEMO_SKIPS[Math.floor(turn / 7) % DEMO_SKIPS.length],
      settings_version: 1,
    };
  }

  const bold = strategy.id === DemoStrategy.BIG_ODDS || strategy.id === DemoStrategy.UNDERDOG;
  const odds = bold ? 4.5 + (turn % 4) * 0.8 : 1.6 + (turn % 5) * 0.16;
  const stake = 1_500 + ((turn * 37 + place * 11) % 12) * 100;
  const bet = {
    ...base,
    pick: turn % 3 === 0 ? no : yes,
    odds: Number(odds.toFixed(2)),
    stake,
    settings_version: 1,
  };

  if (turn === 0 && !strategy.real) {
    return { ...bet, state: BetState.OPEN };
  }

  if (turn % 11 === 5) {
    return { ...bet, state: BetState.REFUNDED, net: 0 };
  }

  const won = bold ? turn % 6 === 1 : turn % 5 < 3;

  return won
    ? { ...bet, state: BetState.WON, net: Math.round(stake * (bet.odds - 1)) }
    : { ...bet, state: BetState.LOST, net: -stake };
};

const betsOf = ({ streamers }: ChannelsType, strategy: BetStrategyType): StrategyBetType[] =>
  streamers
    .filter(({ strategies }) => strategies.includes(strategy.id) && !restarted.has(strategy.id))
    .flatMap(({ login }, place) =>
      Array.from({ length: PLAYED_BETS }, (_, turn) =>
        betOf(strategy, STRATEGIES.indexOf(strategy) * 10 + place, login, turn),
      ),
    );

const isDone = ({ state }: StrategyBetType): boolean =>
  state === BetState.WON || state === BetState.LOST;

const sum = (values: number[]): number => values.reduce((total, value) => total + value, 0);

const countOf = (bets: StrategyBetType[], state: BetState): number =>
  bets.filter((bet) => bet.state === state).length;

// ! The deepest fall from the highest total, oldest bet first.
const drawdownOf = (bets: StrategyBetType[]): number => {
  let [total, top, fall] = [0, 0, 0];

  for (const { net } of bets.toReversed()) {
    total += net ?? 0;
    top = Math.max(top, total);
    fall = Math.max(fall, top - total);
  }

  return fall;
};

// ! One switched to the other kind of points starts from nothing there, as in the core.
export const demoStrategyResults = (points: ChannelPointsSettingsType): StrategyResultType[] =>
  STRATEGIES.filter(({ id }) => points.strategies.some((one) => one.id === id)).map((strategy) => {
    const bets = betsOf(points, strategy);
    const done = bets.filter(isDone);
    const net = sum(done.map((bet) => bet.net ?? 0));

    return {
      strategy_id: strategy.id,
      real: strategy.real,
      bets: bets.filter((bet) => bet.stake !== undefined).length,
      won: countOf(bets, BetState.WON),
      lost: countOf(bets, BetState.LOST),
      refunded: countOf(bets, BetState.REFUNDED),
      open: countOf(bets, BetState.OPEN),
      staked: sum(done.map((bet) => bet.stake ?? 0)),
      net,
      drawdown: drawdownOf(done),
      balances: strategy.real
        ? []
        : [...new Set(bets.map(({ channel }) => channel))].map((channel) => ({
            channel,
            balance:
              strategy.balance +
              sum(done.filter((bet) => bet.channel === channel).map((bet) => bet.net ?? 0)),
          })),
    };
  });

const SHOWN: Record<BetsShown, (bet: StrategyBetType) => boolean> = {
  [BetsShown.ALL]: (bet) => bet.state !== BetState.UNBET,
  [BetsShown.WON]: (bet) => bet.state === BetState.WON,
  [BetsShown.LOST]: (bet) => bet.state === BetState.LOST,
  [BetsShown.REFUNDED]: (bet) => bet.state === BetState.REFUNDED,
  [BetsShown.UNBET]: (bet) => bet.state === BetState.UNBET,
};

const chosen = (
  query: Pick<
    StrategyHistoryQueryType,
    "account_id" | "real" | "strategy_id" | "channel" | "since"
  >,
): StrategyBetType[] => {
  const points = demo.accounts.find(({ id }) => id === query.account_id)?.settings.channel_points;

  if (!points) {
    return [];
  }

  const sinceMs = query.since ? Date.parse(query.since) : -Infinity;

  return STRATEGIES.filter(
    ({ id, real }) =>
      real === query.real &&
      points.strategies.some((one) => one.id === id) &&
      (query.strategy_id === undefined || query.strategy_id === id),
  )
    .flatMap((strategy) => betsOf(points, strategy))
    .filter(
      (bet) =>
        Date.parse(bet.at) >= sinceMs &&
        (query.channel === undefined || query.channel === bet.channel),
    )
    .sort(newestFirst);
};

const skipsOf = (bets: StrategyBetType[]): SkipTotalType[] => {
  const totals: SkipTotalType[] = [];

  for (const { strategy_id, no_bet } of bets) {
    if (!no_bet) {
      continue;
    }

    const known = totals.find((one) => one.strategy_id === strategy_id && one.skip === no_bet.skip);

    if (known) {
      known.count += 1;
    } else {
      totals.push({ strategy_id, skip: no_bet.skip, count: 1 });
    }
  }

  return totals.sort((a, b) => b.count - a.count);
};

export const demoStrategyHistory = (
  query: StrategyHistoryQueryType,
): StrategyHistoryResponseType => {
  const { account_id, real } = query;
  const bets = chosen(query);
  const done = bets.filter(isDone);
  const { before_at: at, before_strategy, before_prediction } = query;
  const shown = bets.filter(SHOWN[query.shown]).filter(
    (bet) =>
      !at ||
      newestFirst(bet, {
        at,
        strategy_id: before_strategy ?? "",
        prediction_id: before_prediction ?? "",
      }) > 0,
  );
  const limit = query.limit ?? shown.length;

  return {
    bets: shown.slice(0, limit),
    more: shown.length > limit,
    skips: skipsOf(bets),
    channels: [...new Set(chosen({ account_id, real }).map(({ channel }) => channel))].sort(),
    totals: {
      bets: bets.filter((bet) => bet.stake !== undefined).length,
      won: countOf(bets, BetState.WON),
      lost: countOf(bets, BetState.LOST),
      refunded: countOf(bets, BetState.REFUNDED),
      unbet: countOf(bets, BetState.UNBET),
      staked: sum(done.map((bet) => bet.stake ?? 0)),
      net: sum(done.map((bet) => bet.net ?? 0)),
    },
  };
};

const exportedStrategies = (bets: StrategyBetType[]) =>
  STRATEGIES.filter(({ id }) => bets.some((bet) => bet.strategy_id === id)).map(
    ({ id, name, balance, predictions: { enabled: _on, ...settings } }) => ({
      strategy_id: id,
      strategy: name,
      starting_balance: balance,
      settings: [{ version: 1, since: iso(BETS_START - DAY_MS), settings }],
      skips: Object.fromEntries(
        skipsOf(bets.filter((bet) => bet.strategy_id === id)).map(({ skip, count }) => [
          skip,
          count,
        ]),
      ),
    }),
  );

export const demoBetsExport = (query: BetsExportQueryType): BetsExportResponseType => {
  const every = chosen(query);
  const bets = every.filter(SHOWN[query.shown]);
  const lines = bets.map((bet) =>
    [
      bet.at,
      bet.channel,
      bet.strategy_id,
      bet.title,
      bet.pick,
      bet.odds,
      bet.stake,
      bet.state,
      bet.net,
    ]
      .map((cell) => `"${String(cell ?? "").replaceAll('"', '""')}"`)
      .join(","),
  );

  return {
    content:
      query.format === ExportFormat.JSON
        ? JSON.stringify({ strategies: exportedStrategies(every), bets }, null, 2)
        : lines.join("\r\n"),
    bets: bets.length,
    truncated: false,
  };
};

const keyOf = (accountId: string, login: string): string => `${accountId}:${login}`;

export const demoResumeBetting = (accountId: string, login: string): void => {
  resumed.add(keyOf(accountId, login));
};

export const demoRestartStrategy = (strategyId: string): void => {
  restarted.add(strategyId);
};

export const demoBetLoss = (
  accountId: string,
  points: ChannelPointsSettingsType,
  login: string,
): BetLossType | undefined => {
  const streamer = points.streamers.find((one) => one.login === login);
  const real = streamer && realStrategyOf(points, streamer);
  const limit = real ? activeValue(real.predictions, "loss_limit") : null;

  return limit === null || resumed.has(keyOf(accountId, login))
    ? undefined
    : { lost: LOST, stopped_at: LOST >= limit ? new Date().toISOString() : undefined };
};
