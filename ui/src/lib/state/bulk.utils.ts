import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { sameValue } from "../compare.utils";
import { realBetsOf, strategyName } from "../points/strategies";

export type AccountChangeType = (
  settings: AccountSettingsType,
  target: AccountSnapshotType,
) => void;

const settingsAfter = (
  target: AccountSnapshotType,
  changes: AccountChangeType[],
): AccountSettingsType => {
  const after: AccountSettingsType = JSON.parse(JSON.stringify(target.settings));

  for (const change of changes) {
    change(after, target);
  }

  return after;
};

export const wouldChange = (target: AccountSnapshotType, changes: AccountChangeType[]): boolean =>
  !sameValue(target.settings, settingsAfter(target, changes));

// ! The strategies with a history that a change leaves out: their bets go with them.
export const strategiesLost = (
  target: AccountSnapshotType,
  changes: AccountChangeType[],
): { strategies: number; bets: number } => {
  const kept = new Set(
    settingsAfter(target, changes).channel_points.strategies.map(({ id }) => id),
  );
  const lost = target.strategy_results.filter(
    ({ strategy_id, bets }) => bets > 0 && !kept.has(strategy_id),
  );

  return {
    strategies: new Set(lost.map(({ strategy_id }) => strategy_id)).size,
    bets: lost.reduce((sum, { bets }) => sum + bets, 0),
  };
};

// ! The names of the strategies that will bet real channel points on a channel, or on those to come, where none
// did, or that were virtual.
export const newRealBets = (
  target: AccountSnapshotType,
  changes: AccountChangeType[],
): string[] => {
  const own = target.settings.channel_points;
  const before = new Set(realBetsOf(own).map(({ login }) => login));
  const virtual = new Set(own.strategies.filter(({ real }) => !real).map(({ id }) => id));

  const after = settingsAfter(target, changes).channel_points;
  const starting = new Set(
    realBetsOf(after)
      .filter(({ login, strategyId }) => !before.has(login) || virtual.has(strategyId))
      .map(({ strategyId }) => strategyId),
  );

  return after.strategies
    .filter(({ id }) => starting.has(id))
    .map((one) => strategyName(one, after.strategies));
};
