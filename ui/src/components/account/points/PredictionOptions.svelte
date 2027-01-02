<script lang="ts">
  import { FILTER_OP_SYMBOLS, U32_MAX } from "../../../lib/accounts/predictions.constants";
  import {
    activeValue,
    FILTER_BY_LABELS,
    STRATEGY_LABELS,
    switchValue,
  } from "../../../lib/accounts/predictions.utils";
  import type { BetFilterType } from "../../../lib/bindings/BetFilterType";
  import { BetTiming } from "../../../lib/bindings/BetTiming";
  import { FilterBy } from "../../../lib/bindings/FilterBy";
  import { FilterOp } from "../../../lib/bindings/FilterOp";
  import type { PredictionSettingsType } from "../../../lib/bindings/PredictionSettingsType";
  import { Strategy } from "../../../lib/bindings/Strategy";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { STAKE_DECIMALS } from "../../../lib/points/strategies.constants";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import FormField from "../../ui/FormField.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import SwitchedPart from "../../ui/SwitchedPart.svelte";
  import { MenuAlign } from "../../ui/menu.constants";
  import { mergeFilters } from "../../../lib/points/accepted-titles";
  import BetRules from "./BetRules.svelte";
  import OutcomeTitles from "./OutcomeTitles.svelte";
  import TitleChips from "./TitleChips.svelte";

  // ! What a strategy bets on, when and how much. `real`: with the account's own channel points; its
  // loss limit counts nothing until then. `id`: several sets of options can stand on one screen.
  type PredictionOptionsPropsType = {
    predictions: PredictionSettingsType;
    real: boolean;
    id: string;
    // ! The strategy these options are of, by its id.
    strategyId: string;
  };

  type NumberFieldType = keyof Pick<
    PredictionSettingsType,
    | "max_points"
    | "min_points"
    | "delay_seconds"
    | "timing_percent"
    | "percentage_gap"
    | "min_bettors"
    | "min_elapsed_seconds"
  >;

  let {
    predictions = $bindable(),
    real,
    id: prefix,
    strategyId,
  }: PredictionOptionsPropsType = $props();

  const limits = $derived(coreLimits());

  const strategyOptions = $derived(
    Object.values(Strategy).map((strategy) => ({
      value: strategy,
      label: STRATEGY_LABELS[strategy](),
      description: strategy === Strategy.SMART ? t.strategy_smart_hint() : undefined,
    })),
  );

  const filterByOptions = $derived(
    Object.values(FilterBy).map((by) => ({ value: by, label: FILTER_BY_LABELS[by]() })),
  );

  const filterOpOptions = Object.values(FilterOp).map((op) => ({
    value: op,
    label: FILTER_OP_SYMBOLS[op],
  }));

  const timingOptions = $derived([
    {
      value: BetTiming.AT_OPEN,
      label: t.bet_timing_at_open(),
      description: t.bet_timing_at_open_hint({
        smart: strong(t.strategy_smart()),
        table: strong(t.strategy_rules()),
      }),
    },
    {
      value: BetTiming.BEFORE_CLOSE,
      label: t.bet_timing_before_close(),
      description: t.bet_timing_before_close_hint(),
    },
    {
      value: BetTiming.PERCENT,
      label: t.bet_timing_percent(),
      description: t.bet_timing_percent_hint(),
    },
    {
      value: BetTiming.WHEN_READY,
      label: t.bet_timing_when_ready(),
      description: real ? t.bet_timing_when_ready_hint() : t.bet_timing_when_ready_virtual_hint(),
    },
  ]);

  const timing = $derived(predictions.timing);
  const strategy = $derived(predictions.strategy);
  // ! Without the stake of its own the grid's next field takes the first place.
  const fieldsBeforeMinimum = $derived(strategy !== Strategy.RULES);
  const stakeMin = $derived(limits.bet_percentage_min_tenths / 10);
  const minOddsFloor = $derived(limits.bet_min_odds_min_hundredths / 100);
  const FILTER: BetFilterType = { by: FilterBy.ODDS, op: FilterOp.GTE, value: 1.5 };

  const filtered = $derived(activeValue(predictions, "filter") !== null);
  const filter = $derived(predictions.filter ?? FILTER);
  const minOddsOn = $derived(activeValue(predictions, "min_odds") !== null);
  const minOddsDefault = $derived(limits.bet_min_odds_default_hundredths / 100);
  const limited = $derived(activeValue(predictions, "loss_limit") !== null);

  const setNumber = (
    field: NumberFieldType,
    input: HTMLInputElement,
    min: number,
    max: number,
  ): void => {
    predictions[field] = boundNumberInput(input, min, max);
  };
</script>

{#snippet numberField(
  id: string,
  label: string,
  field: NumberFieldType,
  min: number,
  max: number | undefined,
  hint: string | undefined,
)}
  <FormField {id} {label} {hint}>
    <Input
      {id}
      type="number"
      {min}
      {max}
      value={predictions[field]}
      onchange={(event) => setNumber(field, event.currentTarget, min, max ?? U32_MAX)}
    />
  </FormField>
{/snippet}

<div class="flex flex-col gap-4">
  <FormField id="{prefix}-rule" label={t.bets_rule()}>
    <Select
      id="{prefix}-rule"
      value={predictions.strategy}
      options={strategyOptions}
      label={t.bets_rule()}
      align={MenuAlign.LEFT}
      onchange={(strategy) => (predictions.strategy = strategy)}
    />
  </FormField>
  {#if strategy === Strategy.OUTCOME_TITLE}
    <OutcomeTitles
      id="{prefix}-outcome-titles"
      {strategyId}
      titles={predictions.outcome_titles}
      onchange={(titles) => (predictions.outcome_titles = titles)}
    />
  {:else if strategy === Strategy.RULES}
    <BetRules
      id={prefix}
      rules={predictions.rules}
      onchange={(rules) => (predictions.rules = rules)}
    />
  {/if}
  <FormField
    id="{prefix}-timing"
    label={t.streamer_predictions_timing()}
    hint={timingOptions.find((option) => option.value === timing)?.description}
  >
    <Select
      id="{prefix}-timing"
      value={timing}
      options={timingOptions}
      label={t.streamer_predictions_timing()}
      align={MenuAlign.LEFT}
      onchange={(value) => (predictions.timing = value)}
    />
  </FormField>
  <div class="grid grid-cols-2 gap-3">
    {#if fieldsBeforeMinimum}
      <FormField id="{prefix}-p1" label={t.streamer_predictions_percentage()}>
        <Input
          id="{prefix}-p1"
          type="number"
          min={stakeMin}
          max={limits.bet_percentage_max}
          step="any"
          value={predictions.percentage}
          onchange={(event) =>
            (predictions.percentage = boundNumberInput(
              event.currentTarget,
              stakeMin,
              limits.bet_percentage_max,
              STAKE_DECIMALS,
            ))}
        />
      </FormField>
    {/if}
    {@render numberField(
      `${prefix}-p2`,
      t.streamer_predictions_max(),
      "max_points",
      limits.bet_points_min,
      limits.bet_points_max,
      undefined,
    )}
    <div class={fieldsBeforeMinimum && timing === BetTiming.AT_OPEN ? "col-span-2" : undefined}>
      {@render numberField(
        `${prefix}-p3`,
        t.streamer_predictions_min(),
        "min_points",
        limits.bet_points_min,
        undefined,
        undefined,
      )}
    </div>
    {#if timing === BetTiming.BEFORE_CLOSE}
      {@render numberField(
        `${prefix}-p4`,
        t.streamer_predictions_delay(),
        "delay_seconds",
        limits.bet_delay_seconds_min,
        limits.bet_delay_seconds_max,
        undefined,
      )}
    {:else if timing === BetTiming.WHEN_READY}
      <div class={fieldsBeforeMinimum ? undefined : "col-span-2"}>
        {@render numberField(
          `${prefix}-elapsed`,
          t.streamer_min_elapsed(),
          "min_elapsed_seconds",
          0,
          limits.bet_elapsed_seconds_max,
          undefined,
        )}
      </div>
    {:else if timing === BetTiming.PERCENT}
      {@render numberField(
        `${prefix}-p5`,
        t.streamer_predictions_timing_percent(),
        "timing_percent",
        limits.bet_timing_percent_min,
        limits.bet_timing_percent_max,
        undefined,
      )}
    {/if}
  </div>
  {#if strategy === Strategy.SMART}
    {@render numberField(
      `${prefix}-gap`,
      t.streamer_predictions_gap(),
      "percentage_gap",
      limits.bet_gap_percent_min,
      limits.bet_gap_percent_max,
      t.streamer_predictions_gap_hint(),
    )}
  {/if}
  {#if strategy === Strategy.SMART || strategy === Strategy.RULES}
    {@render numberField(
      `${prefix}-min-bettors`,
      t.streamer_predictions_min_bettors(),
      "min_bettors",
      limits.bet_min_bettors_min,
      limits.bet_min_bettors_max,
      t.streamer_predictions_min_bettors_hint(),
    )}
  {/if}
  <div class="flex flex-col">
    <Setting
      title={t.streamer_predictions_stealth()}
      description={t.streamer_predictions_stealth_hint()}
      checked={predictions.stealth}
      disabled={false}
      onchange={(value) => (predictions.stealth = value)}
    />
    <!-- ! The first to vote has nobody opposite, and bets on purpose. -->
    {#if timing !== BetTiming.AT_OPEN || strategy === Strategy.RULES}
      <Setting
        title={t.streamer_skip_unopposed()}
        description={t.streamer_skip_unopposed_hint()}
        checked={predictions.skip_unopposed}
        disabled={false}
        onchange={(value) => (predictions.skip_unopposed = value)}
      />
    {/if}
    <Setting
      title={t.streamer_predictions_filter()}
      description={t.streamer_predictions_filter_hint()}
      checked={filtered}
      disabled={false}
      onchange={(value) => switchValue(predictions, "filter", value, { ...FILTER })}
    />
    <SwitchedPart on={filtered} class="grid grid-cols-[2fr_1fr_1fr] gap-3">
      <FormField id="{prefix}-filter-by" label={t.streamer_predictions_filter_by()}>
        <Select
          id="{prefix}-filter-by"
          value={filter.by}
          options={filterByOptions}
          label={t.streamer_predictions_filter_by()}
          align={MenuAlign.LEFT}
          onchange={(by) => (predictions.filter = { ...filter, by })}
        />
      </FormField>
      <FormField id="{prefix}-filter-op" label={t.streamer_predictions_filter_op()}>
        <Select
          id="{prefix}-filter-op"
          value={filter.op}
          options={filterOpOptions}
          label={t.streamer_predictions_filter_op()}
          align={MenuAlign.LEFT}
          onchange={(op) => (predictions.filter = { ...filter, op })}
        />
      </FormField>
      <FormField id="{prefix}-filter-value" label={t.streamer_predictions_filter_value()}>
        <Input
          id="{prefix}-filter-value"
          type="number"
          step="any"
          value={filter.value}
          onchange={(event) => {
            const value = Number(event.currentTarget.value) || 0;

            event.currentTarget.value = String(value);
            predictions.filter = { ...filter, value };
          }}
        />
      </FormField>
    </SwitchedPart>
  </div>
  <TitleChips
    id="{prefix}-title-filters"
    label={t.title_filters()}
    hint={t.title_filters_hint()}
    placeholder={t.title_filters_add()}
    items={predictions.title_filters}
    textOf={({ text }) => text}
    withTexts={(texts) =>
      mergeFilters(
        predictions.title_filters,
        texts.map((text) => ({ text, enabled: true })),
      )}
    onchange={(filters) => (predictions.title_filters = filters)}
  />
  <div class="flex flex-col">
    <Setting
      title={t.streamer_min_odds()}
      description={t.streamer_min_odds_hint()}
      checked={minOddsOn}
      disabled={false}
      onchange={(on) => switchValue(predictions, "min_odds", on, minOddsDefault)}
    />
    <SwitchedPart on={minOddsOn}>
      <FormField id="{prefix}-min-odds" label={t.streamer_min_odds_value()}>
        <Input
          id="{prefix}-min-odds"
          type="number"
          min={minOddsFloor}
          max={limits.bet_min_odds_max}
          step="any"
          value={predictions.min_odds ?? minOddsDefault}
          onchange={(event) =>
            (predictions.min_odds = boundNumberInput(
              event.currentTarget,
              minOddsFloor,
              limits.bet_min_odds_max,
              2,
            ))}
        />
      </FormField>
    </SwitchedPart>
    <Setting
      title={t.streamer_loss_limit()}
      description={real
        ? t.streamer_loss_limit_hint()
        : `${t.streamer_loss_limit_hint()} ${t.bets_loss_limit_virtual()}`}
      checked={limited}
      disabled={false}
      onchange={(on) => switchValue(predictions, "loss_limit", on, limits.bet_loss_limit_default)}
    />
    <SwitchedPart on={limited} class="pb-3">
      <FormField id="{prefix}-loss-limit" label={t.streamer_loss_limit_value()}>
        <Input
          id="{prefix}-loss-limit"
          type="number"
          min={limits.bet_loss_limit_min}
          max={U32_MAX}
          value={predictions.loss_limit ?? limits.bet_loss_limit_default}
          onchange={(event) =>
            (predictions.loss_limit = boundNumberInput(
              event.currentTarget,
              limits.bet_loss_limit_min,
              U32_MAX,
            ))}
        />
      </FormField>
    </SwitchedPart>
  </div>
</div>
