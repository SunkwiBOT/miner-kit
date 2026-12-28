import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { VirtualResultType } from "../bindings/VirtualResultType";
import type { VirtualStrategyType } from "../bindings/VirtualStrategyType";
import { streamerView } from "../accounts/streamer-view.utils";
import { formatPercent, number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { randomId } from "../ids.utils";
import { pointsText, strong } from "../text.utils";
import { EMPTY_VALUE } from "../../components/ui/ui.constants";
import { VirtualFigure, VirtualSort } from "./virtual-strategies.constants";

// ! `result`: none until the core has read what was just saved.
export type VirtualEntryType = {
  login: string;
  // ! Whether its channel is on in the list: a channel turned off places no virtual bet.
  channelOn: boolean;
  strategy: VirtualStrategyType;
  result: VirtualResultType | undefined;
};

export type VirtualFigureType = {
  key: VirtualFigure;
  label: string;
  value: string;
  hint?: string;
  tone?: string;
};

export const newVirtualStrategy = (
  streamer: StreamerSettingsType,
  limits: CoreLimitsType,
): VirtualStrategyType => ({
  id: randomId(),
  name: t.virtual_default_name({ number: streamer.virtual_strategies.length + 1 }),
  balance: limits.virtual_balance_default,
  predictions: {
    ...streamer.predictions,
    enabled: true,
    // ! The real balance's minimum means nothing to a virtual one.
    min_points: limits.bet_points_min,
    loss_limit: undefined,
    loss_limit_enabled: undefined,
  },
});

export const virtualEntries = (account: AccountSnapshotType): VirtualEntryType[] =>
  account.settings.channel_points.streamers.flatMap(({ login, enabled, virtual_strategies }) => {
    const results = streamerView(account, login)?.virtual_results ?? [];

    return virtual_strategies.map((strategy) => ({
      login,
      channelOn: enabled,
      strategy,
      result: results.find((one) => one.strategy_id === strategy.id),
    }));
  });

const share = (part: number, whole: number): number | null =>
  whole > 0 ? (part * 100) / whole : null;

// ! A bet still open, or paid back, says nothing of a strategy yet.
const settled = ({ won, lost }: VirtualResultType): boolean => won + lost > 0;

const SORT_VALUES: Record<VirtualSort, (result: VirtualResultType) => number | null> = {
  [VirtualSort.NET]: (result) => (settled(result) ? result.net : null),
  [VirtualSort.ROI]: ({ net, staked }) => share(net, staked),
  [VirtualSort.WIN_RATE]: ({ won, lost }) => share(won, won + lost),
  [VirtualSort.BETS]: ({ bets }) => bets,
  [VirtualSort.DRAWDOWN]: (result) => (settled(result) ? -result.drawdown : null),
};

// ! The best first; a strategy without a settled bet has nothing to compare: it goes after them,
// one without any bet last, in the order of the channels.
export const sortVirtual = (entries: VirtualEntryType[], sort: VirtualSort): VirtualEntryType[] => {
  const rank = ({ result }: VirtualEntryType): number =>
    result && result.bets > 0
      ? (SORT_VALUES[sort](result) ?? Number.NEGATIVE_INFINITY)
      : Number.NEGATIVE_INFINITY;
  const played = ({ result }: VirtualEntryType): number => (result && result.bets > 0 ? 1 : 0);

  return entries.toSorted((a, b) => {
    const [first, second] = [rank(a), rank(b)];

    return played(b) - played(a) || (first === second ? 0 : second - first);
  });
};

const signed = (value: number): string => (value > 0 ? `+${number(value)}` : number(value));

// ! Before a first settled bet there is no rate to tell.
const percent = (value: number | null): string =>
  strong(value === null ? EMPTY_VALUE : formatPercent(value));

const netTone = (net: number): string | undefined => {
  if (net === 0) {
    return undefined;
  }

  return net > 0 ? "text-success-emphasis" : "text-destructive";
};

export const virtualFigures = (result: VirtualResultType, login: string): VirtualFigureType[] => {
  const amount = (value: string): string => pointsText(value, login);

  return [
    {
      key: VirtualFigure.BALANCE,
      label: t.virtual_balance(),
      value: amount(number(result.balance)),
    },
    {
      key: VirtualFigure.NET,
      label: t.virtual_net(),
      value: amount(signed(result.net)),
      tone: netTone(result.net),
    },
    {
      key: VirtualFigure.ROI,
      label: t.virtual_roi(),
      value: percent(SORT_VALUES[VirtualSort.ROI](result)),
      hint: t.virtual_roi_hint(),
    },
    {
      key: VirtualFigure.WIN_RATE,
      label: t.virtual_win_rate(),
      value: percent(SORT_VALUES[VirtualSort.WIN_RATE](result)),
    },
    {
      key: VirtualFigure.DRAWDOWN,
      label: t.virtual_drawdown(),
      value:
        result.drawdown > 0
          ? `${amount(number(-result.drawdown))} ${strong(`(${formatPercent(result.drawdown_percent)})`)}`
          : amount(number(0)),
      hint: t.virtual_drawdown_hint(),
    },
    { key: VirtualFigure.BETS, label: t.virtual_bets(), value: strong(number(result.bets)) },
  ];
};
