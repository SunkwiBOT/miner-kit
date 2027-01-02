import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { BetStrategyType } from "../bindings/BetStrategyType";
import { BetTiming } from "../bindings/BetTiming";
import type { ChannelPointsSettingsType } from "../bindings/ChannelPointsSettingsType";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import { Strategy } from "../bindings/Strategy";
import type { PredictionSkip } from "../bindings/PredictionSkip";
import type { SkipTotalType } from "../bindings/SkipTotalType";
import type { StrategyBetType } from "../bindings/StrategyBetType";
import type { StrategyResultType } from "../bindings/StrategyResultType";
import { STRATEGY_LABELS } from "../accounts/predictions.utils";
import { formatPercent, number, points as pointsAmount } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { sameValue } from "../compare.utils";
import { randomId } from "../ids.utils";
import { strong } from "../text.utils";
import { STAKE_DECIMALS, StrategySort } from "./strategies.constants";
import { titlesText } from "./accepted-titles";

// ! Virtual until the user says otherwise.
export const newStrategy = (fresh: BetStrategyType): BetStrategyType => ({
  ...fresh,
  id: randomId(),
});

const stakeText = ({ percentage }: PredictionSettingsType): string =>
  formatPercent(percentage, STAKE_DECIMALS);

const autoName = ({ predictions }: BetStrategyType): string =>
  predictions.strategy === Strategy.RULES
    ? STRATEGY_LABELS[predictions.strategy]()
    : `${STRATEGY_LABELS[predictions.strategy]()} ${stakeText(predictions)}`;

// ! A strategy without a name takes one from its settings, numbered when several would read the
// same: the ones of before the strategies had names all come so.
export const strategyName = (
  strategy: BetStrategyType,
  all: readonly BetStrategyType[],
): string => {
  const own = strategy.name.trim();

  if (own) {
    return own;
  }

  const name = autoName(strategy);
  const twins = all.filter((one) => !one.name.trim() && autoName(one) === name);
  const place = twins.findIndex((one) => one.id === strategy.id);

  return place > 0 ? `${name} (${number(place + 1)})` : name;
};

const timingText = ({ timing, ...bets }: PredictionSettingsType): string => {
  switch (timing) {
    case BetTiming.AT_OPEN:
      return t.bets_line_open();
    case BetTiming.BEFORE_CLOSE:
      return t.bets_line_before_close({ seconds: strong(number(bets.delay_seconds)) });
    case BetTiming.PERCENT:
      return t.bets_line_percent({ percent: strong(formatPercent(bets.timing_percent)) });
    case BetTiming.WHEN_READY:
      return t.bets_line_ready();
  }
};

const ruleText = ({ strategy, outcome_titles }: PredictionSettingsType): string =>
  strategy === Strategy.OUTCOME_TITLE && outcome_titles.some(({ enabled }) => enabled)
    ? t.bets_line_titles({ titles: titlesText(outcome_titles) })
    : STRATEGY_LABELS[strategy]();

// ! What it does, in a few words: its rule, its stake, its moment and its maximum.
export const strategyLine = ({ predictions }: BetStrategyType): string[] => [
  ruleText(predictions),
  ...(predictions.strategy === Strategy.RULES
    ? []
    : [t.bets_line_stake({ percent: strong(stakeText(predictions)) })]),
  timingText(predictions),
  t.bets_line_maximum({ points: pointsAmount(predictions.max_points) }),
];

type HolderType = { strategies: string[] };

// ! Whatever lists strategies: each channel, and the ones to come.
const holders = ({ streamers, follow_sync }: ChannelPointsSettingsType): HolderType[] => [
  ...streamers,
  follow_sync.options,
];

const realIds = (points: ChannelPointsSettingsType): Set<string> =>
  new Set(points.strategies.filter(({ real }) => real).map(({ id }) => id));

export const realStrategyOf = (
  points: ChannelPointsSettingsType,
  { strategies }: HolderType,
): BetStrategyType | undefined =>
  points.strategies.find(({ id, real }) => real && strategies.includes(id));

// ! Where real points are bet as these settings stand, and by which strategy; `null` for the channels
// to come.
export const realBetsOf = (
  points: ChannelPointsSettingsType,
): { login: string | null; strategyId: string }[] => {
  const places: { login: string | null; holder: HolderType }[] = [
    ...points.streamers
      .filter(({ enabled }) => enabled)
      .map((streamer) => ({ login: streamer.login, holder: streamer })),
    ...(points.follow_sync.enabled ? [{ login: null, holder: points.follow_sync.options }] : []),
  ];

  return places.flatMap(({ login, holder }) => {
    const strategy = points.enabled ? realStrategyOf(points, holder) : undefined;

    return strategy?.predictions.enabled ? [{ login, strategyId: strategy.id }] : [];
  });
};

export const virtualStrategiesOf = (
  points: ChannelPointsSettingsType,
  { strategies }: HolderType,
): BetStrategyType[] =>
  points.strategies.filter(({ id, real }) => !real && strategies.includes(id));

export const channelsOf = (points: ChannelPointsSettingsType, id: string): string[] =>
  points.streamers.filter(({ strategies }) => strategies.includes(id)).map(({ login }) => login);

// ! The channels a strategy would take from another one by betting real points on them.
export const takenBy = (
  points: ChannelPointsSettingsType,
  id: string,
): { login: string; from: BetStrategyType }[] =>
  points.streamers.flatMap((streamer) => {
    const from = realStrategyOf(points, streamer);

    return from && from.id !== id && streamer.strategies.includes(id)
      ? [{ login: streamer.login, from }]
      : [];
  });

// ! What already tries as many virtual strategies as it can, among what lists that one: channels, and
// the ones to come.
export const fullOfVirtual = (
  points: ChannelPointsSettingsType,
  id: string,
  maximum: number,
): { logins: string[]; toCome: boolean } => {
  const full = (holder: HolderType): boolean =>
    holder.strategies.includes(id) &&
    virtualStrategiesOf(points, holder).filter((one) => one.id !== id).length >= maximum;

  return {
    logins: points.streamers.filter(full).map(({ login }) => login),
    toCome: full(points.follow_sync.options),
  };
};

// ! One strategy with real points at most: the last one chosen takes the place of the other.
const join = (points: ChannelPointsSettingsType, holder: HolderType, id: string): void => {
  const reals = realIds(points);
  const kept = holder.strategies.filter((one) => one !== id && !(reals.has(id) && reals.has(one)));

  holder.strategies = [...kept, id];
};

export const setStrategyChannels = (
  settings: AccountSettingsType,
  id: string,
  logins: ReadonlySet<string>,
): void => {
  const points = settings.channel_points;

  for (const streamer of points.streamers) {
    if (!logins.has(streamer.login)) {
      streamer.strategies = streamer.strategies.filter((one) => one !== id);
    } else if (!streamer.strategies.includes(id)) {
      join(points, streamer, id);
    }
  }
};

export const setStrategyReal = (settings: AccountSettingsType, id: string, real: boolean): void => {
  const points = settings.channel_points;
  const strategy = points.strategies.find((one) => one.id === id);

  if (!strategy) {
    return;
  }

  strategy.real = real;

  for (const holder of holders(points)) {
    if (holder.strategies.includes(id)) {
      join(points, holder, id);
    }
  }
};

export const saveStrategy = (settings: AccountSettingsType, strategy: BetStrategyType): void => {
  const { strategies } = settings.channel_points;
  const place = strategies.findIndex(({ id }) => id === strategy.id);

  if (place < 0) {
    strategies.push(structuredClone(strategy));
  } else {
    strategies[place] = structuredClone(strategy);
  }
};

// ! A strategy's window edits neither its kind of points nor its switch, which may have changed elsewhere
// while it was open: both stay as they are now. One removed meanwhile comes back virtual.
export const saveEdited = (settings: AccountSettingsType, strategy: BetStrategyType): void => {
  const now = settings.channel_points.strategies.find(({ id }) => id === strategy.id);

  saveStrategy(settings, {
    ...strategy,
    real: now?.real ?? false,
    predictions: {
      ...strategy.predictions,
      enabled: now?.predictions.enabled ?? strategy.predictions.enabled,
    },
  });
};

export const removeStrategy = (settings: AccountSettingsType, id: string): void => {
  const points = settings.channel_points;

  points.strategies = points.strategies.filter((one) => one.id !== id);

  for (const holder of holders(points)) {
    holder.strategies = holder.strategies.filter((one) => one !== id);
  }
};

// ! The same strategy on another account: known by its id, else by the name its user gave it. Its
// channels are that account's own that the source's strategy has too. Gives the id it has there.
export const applyStrategy = (
  settings: AccountSettingsType,
  strategy: BetStrategyType,
  logins: readonly string[],
): string => {
  const points = settings.channel_points;
  const name = strategy.name.trim();
  const known =
    points.strategies.find(({ id }) => id === strategy.id) ??
    points.strategies.find((one) => name !== "" && one.name.trim() === name);
  const id = known?.id ?? strategy.id;

  saveStrategy(settings, { ...strategy, id });
  setStrategyReal(settings, id, strategy.real);
  setStrategyChannels(settings, id, new Set([...channelsOf(points, id), ...logins]));

  return id;
};

// ! Which of an account's own strategies one from elsewhere is: known by its id, else by the name its
// user gave it, else, both without a name, by its very settings.
const OWN_MATCHES: ((own: BetStrategyType, one: BetStrategyType) => boolean)[] = [
  (own, one) => own.id === one.id,
  (own, one) => own.name.trim() !== "" && own.name.trim() === one.name.trim(),
  (own, one) =>
    own.real === one.real &&
    own.name.trim() === one.name.trim() &&
    (own.real || own.balance === one.balance) &&
    sameValue(own.predictions, one.predictions),
];

// ! Channel points settings that come whole from another account or a file: each strategy the
// account already has keeps its id there, and with it its bets.
export const withOwnStrategies = (
  own: readonly BetStrategyType[],
  points: ChannelPointsSettingsType,
): ChannelPointsSettingsType => {
  const ids = new Map<string, string>();
  const free = new Set(own);

  for (const matches of OWN_MATCHES) {
    for (const strategy of points.strategies) {
      const known = ids.has(strategy.id)
        ? undefined
        : [...free].find((one) => matches(one, strategy));

      if (known) {
        ids.set(strategy.id, known.id);
        free.delete(known);
      }
    }
  }

  const idOf = (id: string): string => ids.get(id) ?? id;
  const listed = <T extends HolderType>(holder: T): T => ({
    ...holder,
    strategies: holder.strategies.map(idOf),
  });

  return {
    ...points,
    strategies: points.strategies.map((strategy) => ({ ...strategy, id: idOf(strategy.id) })),
    streamers: points.streamers.map(listed),
    follow_sync: { ...points.follow_sync, options: listed(points.follow_sync.options) },
  };
};

// ! The strategies `ids` name on another account, made there too when it has none of them.
export const bringStrategies = (
  settings: AccountSettingsType,
  strategies: readonly BetStrategyType[],
  ids: readonly string[],
): string[] =>
  strategies
    .filter(({ id }) => ids.includes(id))
    .map((strategy) => applyStrategy(settings, strategy, []));

// ! `result`: none until the core has read what was just saved.
export type StrategyEntryType = {
  strategy: BetStrategyType;
  name: string;
  logins: string[];
  result: StrategyResultType | undefined;
};

export const strategyEntries = (account: AccountSnapshotType): StrategyEntryType[] => {
  const points = account.settings.channel_points;

  return points.strategies.map((strategy) => ({
    strategy,
    name: strategyName(strategy, points.strategies),
    logins: channelsOf(points, strategy.id),
    result: account.strategy_results.find(
      (one) => one.strategy_id === strategy.id && one.real === strategy.real,
    ),
  }));
};

// ! Each channel starts with the strategy's own balance: those it is on, and those it left after a bet,
// whose bets stay in its net. What an open bet staked is counted once it is settled, as in the net.
export const virtualFigures = ({
  strategy,
  logins,
  result,
}: StrategyEntryType): { start: number; balance: number } => {
  const channels = new Set([...logins, ...(result?.balances ?? []).map(({ channel }) => channel)]);
  const start = strategy.balance * channels.size;

  return { start, balance: start + (result?.net ?? 0) };
};

const share = (part: number, whole: number): number | null =>
  whole > 0 ? (part * 100) / whole : null;

// ! A bet still open, or paid back, says nothing of a strategy yet.
const settled = ({ won, lost }: StrategyResultType): boolean => won + lost > 0;

export const STRATEGY_FIGURES: Record<StrategySort, (result: StrategyResultType) => number | null> =
  {
    [StrategySort.NET]: (result) => (settled(result) ? result.net : null),
    [StrategySort.ROI]: ({ net, staked }) => share(net, staked),
    [StrategySort.WIN_RATE]: ({ won, lost }) => share(won, won + lost),
    [StrategySort.BETS]: ({ bets }) => bets,
    [StrategySort.DRAWDOWN]: (result) => (settled(result) ? -result.drawdown : null),
  };

// ! Those with real points first, then the best first; one without a settled bet has nothing to
// compare: it goes after them, in the order they were made.
export const sortStrategies = (
  entries: StrategyEntryType[],
  sort: StrategySort,
): StrategyEntryType[] => {
  const rank = ({ result }: StrategyEntryType): number =>
    (result && result.bets > 0 ? STRATEGY_FIGURES[sort](result) : null) ?? Number.NEGATIVE_INFINITY;

  return entries.toSorted((a, b) => {
    const [first, second] = [rank(a), rank(b)];

    return (
      Number(b.strategy.real) - Number(a.strategy.real) || (first === second ? 0 : second - first)
    );
  });
};

// ! Of every strategy together, the most frequent reason first.
export const skipsByReason = (
  skips: readonly SkipTotalType[],
): { skip: PredictionSkip; count: number }[] => {
  const counts = new Map<PredictionSkip, number>();

  for (const { skip, count } of skips) {
    counts.set(skip, (counts.get(skip) ?? 0) + count);
  }

  return [...counts].map(([skip, count]) => ({ skip, count })).sort((a, b) => b.count - a.count);
};

type BetPlaceType = Pick<StrategyBetType, "at" | "strategy_id" | "prediction_id">;

const compared = (a: string, b: string): number => Number(a > b) - Number(a < b);

// ! The order the core gives a history in: what names a bet decides between two of one moment.
export const newestFirst = (a: BetPlaceType, b: BetPlaceType): number =>
  Date.parse(b.at) - Date.parse(a.at) ||
  compared(b.strategy_id, a.strategy_id) ||
  compared(b.prediction_id, a.prediction_id);

export const signedPoints = (value: number): string =>
  value > 0 ? `+${number(value)}` : number(value);

export const netTone = (net: number): string | undefined => {
  if (net === 0) {
    return undefined;
  }

  return net > 0 ? "text-success-emphasis" : "text-destructive";
};
