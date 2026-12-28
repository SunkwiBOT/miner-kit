<script lang="ts">
  import { tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";

  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import type { VirtualResultType } from "../../../lib/bindings/VirtualResultType";
  import type { VirtualStrategyType } from "../../../lib/bindings/VirtualStrategyType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { noBetReason } from "../../../lib/events/event-text.utils";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { coreLimits } from "../../../lib/state/limits";
  import { nameText, strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import Badge from "../../ui/Badge.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import FormField from "../../ui/FormField.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import Notice from "../../ui/Notice.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Tip from "../../ui/Tip.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { NoticeTone } from "../../ui/ui.constants";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import PredictionOptions from "./PredictionOptions.svelte";
  import VirtualFigures from "./VirtualFigures.svelte";
  import VirtualRestart from "./VirtualRestart.svelte";
  import { newVirtualStrategy, virtualFigures } from "../../../lib/points/virtual-strategies";

  // ! Other settings tried on the channel's real predictions with points that do not exist, side by
  // side. Saved with the channel; only « Start again » acts at once, on what is already saved.
  type VirtualStrategiesPropsType = {
    accountId: string;
    streamer: StreamerSettingsType;
    results: VirtualResultType[];
    // ! The id of the one the window opens on.
    shown?: string;
  };

  let { accountId, streamer = $bindable(), results, shown }: VirtualStrategiesPropsType = $props();

  const limits = $derived(coreLimits());
  const strategies = $derived(streamer.virtual_strategies);

  const open = new SvelteSet<string>();
  let section = $state<HTMLElement | null>(null);
  let restarting = $state<VirtualStrategyType | null>(null);
  let removing = $state<VirtualStrategyType | null>(null);

  const nameField = (id: string): HTMLInputElement | null | undefined =>
    section?.querySelector<HTMLInputElement>(`#virtual-${id}-name`);

  const openOn = async (id: string): Promise<void> => {
    open.add(id);
    await tick();
    nameField(id)?.focus();
  };

  const add = (): void => {
    const strategy = newVirtualStrategy($state.snapshot(streamer), limits);

    streamer.virtual_strategies.push(strategy);
    void openOn(strategy.id);
  };

  $effect(() => {
    if (shown !== undefined) {
      const id = shown;

      untrack(() => void openOn(id));
    }
  });

  // ! The keyboard goes on to the strategy that takes its place, not back to the window's top.
  const remove = async (id: string): Promise<void> => {
    const index = strategies.findIndex((one) => one.id === id);

    streamer.virtual_strategies = strategies.filter((one) => one.id !== id);
    await tick();

    const bins = [
      ...(section?.querySelectorAll<HTMLButtonElement>("[data-virtual-remove] button") ?? []),
    ];

    (
      bins[Math.min(index, bins.length - 1)] ??
      section?.querySelector<HTMLButtonElement>("[data-virtual-add] button")
    )?.focus();
  };

  const toggle = (id: string): void => {
    if (!open.delete(id)) {
      open.add(id);
    }
  };
</script>

<section
  class="flex flex-col gap-3 border-t pt-4"
  aria-label={t.virtual_title()}
  data-virtual-strategies
  bind:this={section}
>
  <div class="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
    <div class="flex min-w-0 flex-col gap-0.5">
      <h3 class="text-sm font-semibold">{t.virtual_title()}</h3>
      <p class="text-hint text-muted-foreground">{t.virtual_hint()}</p>
    </div>
    <span class="contents" data-virtual-add>
      <TextButton
        label={t.virtual_add()}
        icon={IconName.PLUS}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        reason={strategies.length >= limits.virtual_strategies_max
          ? t.virtual_add_maximum({ maximum: strong(limits.virtual_strategies_max) })
          : undefined}
        onclick={add}
      />
    </span>
  </div>
  {#if strategies.length > 0}
    <Notice tone={NoticeTone.INFO} text={t.virtual_safe()} />
  {/if}
  {#each strategies as strategy, index (strategy.id)}
    {@const unfolded = open.has(strategy.id)}
    {@const result = results.find((one) => one.strategy_id === strategy.id)}
    {@const id = `virtual-${strategy.id}`}
    <div class="flex flex-col rounded-lg border" data-virtual-strategy={strategy.name}>
      <div class="flex items-center gap-2 p-3">
        <button
          class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-left text-sm font-semibold"
          type="button"
          aria-expanded={unfolded}
          aria-controls={id}
          onclick={() => toggle(strategy.id)}
        >
          <Icon
            name={IconName.RIGHT}
            size={16}
            class={unfolded ? "rotate-90 transition-transform" : "transition-transform"}
          />
          <Tip text={nameText(strategy.name)} whenCut={true}>
            {#snippet children(props)}
              <span {...props} tabindex="-1" class="min-w-0 truncate">{strategy.name}</span>
            {/snippet}
          </Tip>
          {#if !result}<Badge text={t.virtual_unsaved()} meaning={BadgeMeaning.PENDING} />{/if}
        </button>
        <span class="flex shrink-0 items-center gap-1.5">
          <Toggle
            checked={strategy.predictions.enabled}
            disabled={false}
            label={t.virtual_enabled({ name: strategy.name })}
            onchange={(on) => (strategy.predictions.enabled = on)}
          />
          {#if result}
            <IconButton
              icon={IconName.UNDO}
              label={t.virtual_restart_named({ name: strategy.name })}
              tooltip={t.virtual_restart()}
              busy={false}
              disabled={result.bets === 0}
              reason={result.bets === 0 ? t.virtual_no_bet() : undefined}
              variant={ButtonVariant.GHOST}
              size={ButtonSize.SM}
              onclick={() => (restarting = strategy)}
            />
          {/if}
          <span class="contents" data-virtual-remove>
            <IconButton
              icon={IconName.TRASH}
              label={t.virtual_remove_named({ name: strategy.name })}
              tooltip={t.confirm_remove()}
              busy={false}
              disabled={false}
              variant={ButtonVariant.DANGER_GHOST}
              size={ButtonSize.SM}
              onclick={() => {
                if (result && result.bets > 0) {
                  removing = strategy;
                } else {
                  void remove(strategy.id);
                }
              }}
            />
          </span>
        </span>
      </div>
      {#if result}
        <VirtualFigures
          figures={virtualFigures(result, streamer.login)}
          class="border-t px-3 py-2.5"
        />
        {@const reason = result.last_skip && noBetReason(result.last_skip, streamer.login)}
        {#if reason && strategy.predictions.enabled}
          <p class="border-t px-3 py-2 text-hint text-muted-foreground" data-virtual-reason>
            <RichText text={t.virtual_last_skip({ reason })} />
          </p>
        {/if}
      {/if}
      {#if unfolded}
        <div class="flex flex-col gap-4 border-t p-3" {id}>
          <div class="grid gap-3 @md:grid-cols-2">
            <FormField id="{id}-name" label={t.virtual_name()}>
              <Input
                id="{id}-name"
                maxlength={limits.virtual_name_max_length}
                bind:value={strategy.name}
                onblur={() => {
                  if (strategy.name.trim() === "") {
                    strategy.name = t.virtual_default_name({ number: index + 1 });
                  }
                }}
              />
            </FormField>
            <FormField id="{id}-start" label={t.virtual_start()}>
              <Input
                id="{id}-start"
                type="number"
                min={limits.virtual_balance_min}
                max={limits.virtual_balance_max}
                value={strategy.balance}
                onchange={(event) =>
                  (strategy.balance = boundNumberInput(
                    event.currentTarget,
                    limits.virtual_balance_min,
                    limits.virtual_balance_max,
                  ))}
              />
            </FormField>
          </div>
          <PredictionOptions bind:predictions={strategy.predictions} virtual={true} {id} />
        </div>
      {/if}
    </div>
  {/each}
</section>

<VirtualRestart
  {accountId}
  target={restarting && { login: streamer.login, strategy: restarting }}
  onclose={() => (restarting = null)}
/>

<ConfirmDialog
  open={removing !== null}
  title={t.virtual_remove_title()}
  text={t.virtual_remove_text({ name: strong(removing?.name ?? "") })}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    const id = removing?.id;

    removing = null;

    if (id !== undefined) {
      void remove(id);
    }
  }}
  oncancel={() => (removing = null)}
/>
