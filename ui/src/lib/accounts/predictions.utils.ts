import { FilterBy } from "../bindings/FilterBy";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import { Strategy } from "../bindings/Strategy";
import { t } from "../i18n/i18n.svelte";
import { plainText } from "../text.utils";

// ! A value and its switch are two settings (`PredictionSettings::active_*`): off, the value stays and
// nothing reads it.
export const VALUE_SWITCHES = {
  filter: "filter_enabled",
  min_odds: "min_odds_enabled",
  loss_limit: "loss_limit_enabled",
} as const;

type SwitchedKey = keyof typeof VALUE_SWITCHES;

export const activeValue = <K extends SwitchedKey>(
  predictions: PredictionSettingsType,
  key: K,
): NonNullable<PredictionSettingsType[K]> | null =>
  predictions[VALUE_SWITCHES[key]] === false ? null : (predictions[key] ?? null);

// ! Turned on for the first time, it starts from `fallback`.
export const switchValue = <K extends SwitchedKey>(
  predictions: PredictionSettingsType,
  key: K,
  on: boolean,
  fallback: NonNullable<PredictionSettingsType[K]>,
): void => {
  if (on) {
    predictions[key] ??= fallback;
  }

  predictions[VALUE_SWITCHES[key]] = on ? undefined : false;
};

export const STRATEGY_LABELS: Record<Strategy, () => string> = {
  [Strategy.SMART]: () => t.strategy_smart(),
  [Strategy.MOST_VOTED]: () => t.strategy_most_voted(),
  [Strategy.HIGH_ODDS]: () => t.strategy_high_odds(),
  [Strategy.PERCENTAGE]: () => t.strategy_percentage(),
  [Strategy.SMART_MONEY]: () => t.strategy_smart_money(),
  [Strategy.NUMBER1]: () => plainText(t.strategy_number_1()),
  [Strategy.NUMBER2]: () => plainText(t.strategy_number_2()),
  [Strategy.NUMBER3]: () => plainText(t.strategy_number_3()),
  [Strategy.NUMBER4]: () => plainText(t.strategy_number_4()),
  [Strategy.OUTCOME_TITLE]: () => t.strategy_outcome_title(),
  [Strategy.RULES]: () => t.strategy_rules(),
};

export const FILTER_BY_LABELS: Record<FilterBy, () => string> = {
  [FilterBy.ODDS]: () => t.filter_by_odds(),
  [FilterBy.ODDS_PERCENTAGE]: () => t.filter_by_odds_percentage(),
  [FilterBy.PERCENTAGE_USERS]: () => t.filter_by_percentage_users(),
  [FilterBy.TOTAL_USERS]: () => t.filter_by_total_users(),
  [FilterBy.TOTAL_POINTS]: () => t.filter_by_total_points(),
  [FilterBy.DECISION_USERS]: () => t.filter_by_decision_users(),
  [FilterBy.DECISION_POINTS]: () => t.filter_by_decision_points(),
};
