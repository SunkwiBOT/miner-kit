<script lang="ts">
  import type { BetStrategyType } from "../../../lib/bindings/BetStrategyType";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { strategyLine, strategyName } from "../../../lib/points/strategies";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import FormField from "../../ui/FormField.svelte";
  import MultiSelect from "../../ui/MultiSelect.svelte";
  import Select from "../../ui/Select.svelte";
  import { MenuAlign } from "../../ui/menu.constants";

  // ! The strategies a channel takes: one with real points at most, then those with virtual ones.
  type StrategyPicksPropsType = { strategies: readonly BetStrategyType[]; picked: string[] };

  let { strategies, picked = $bindable() }: StrategyPicksPropsType = $props();

  const NONE = "";

  const reals = $derived(strategies.filter(({ real }) => real));
  const virtuals = $derived(strategies.filter(({ real }) => !real));
  const real = $derived(reals.find(({ id }) => picked.includes(id))?.id ?? NONE);
  const maximum = $derived(coreLimits().virtual_strategies_max);
</script>

<div class="flex flex-col gap-4" data-strategy-picks>
  <FormField id="picked-real" label={t.bets_follow_real()} hint={t.bets_follow_hint()}>
    <Select
      id="picked-real"
      value={real}
      options={[
        { value: NONE, label: t.bet_rule_optional() },
        ...reals.map((strategy) => ({
          value: strategy.id,
          label: strategyName(strategy, strategies),
        })),
      ]}
      label={t.bets_follow_real()}
      align={MenuAlign.LEFT}
      onchange={(next) =>
        (picked = [
          ...picked.filter((id) => !reals.some((one) => one.id === id)),
          ...(next === NONE ? [] : [next]),
        ])}
    />
  </FormField>
  {#if virtuals.length > 0}
    <FormField id="picked-virtual" label={t.virtual_title()} hint="">
      <span>
        <MultiSelect
          values={virtuals.map(({ id }) => id).filter((id) => picked.includes(id))}
          options={virtuals.map((strategy) => ({
            value: strategy.id,
            label: strategyName(strategy, strategies),
            description: strategyLine(strategy).join(" · "),
          }))}
          label={t.virtual_title()}
          allLabel={t.bets_all_strategies()}
          noneLabel={t.summary_strategies_none()}
          countLabel={(count) => t.summary_strategies_count({ strategyCount: strong(count) })}
          align={MenuAlign.LEFT}
          searchable={true}
          limit={{ maximum, hint: t.virtual_add_maximum({ maximum: strong(number(maximum)) }) }}
          onchange={(next) =>
            (picked = [...picked.filter((id) => !virtuals.some((one) => one.id === id)), ...next])}
        />
      </span>
    </FormField>
  {/if}
</div>
