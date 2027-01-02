<script lang="ts">
  import { untrack } from "svelte";

  import type { BetStrategyType } from "../../../lib/bindings/BetStrategyType";
  import { sameValue } from "../../../lib/compare.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { strategyName } from "../../../lib/points/strategies";
  import { coreLimits } from "../../../lib/state/limits";
  import { Input } from "$lib/components/ui/input";
  import Dialog from "../../ui/Dialog.svelte";
  import FormField from "../../ui/FormField.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import PredictionOptions from "./PredictionOptions.svelte";

  // ! A strategy's name and settings. `known`: it exists already, else it is being made. What acts
  // at once (`onrestart`, `onremove`) closes the window first.
  type StrategyDialogPropsType = {
    strategy: BetStrategyType | null;
    all: readonly BetStrategyType[];
    known: boolean;
    // ! It has virtual bets to forget.
    played: boolean;
    onsave: (strategy: BetStrategyType) => void;
    onrestart: () => void;
    onremove: () => void;
    onclose: () => void;
  };

  let {
    strategy,
    all,
    known,
    played,
    onsave,
    onrestart,
    onremove,
    onclose,
  }: StrategyDialogPropsType = $props();

  const limits = $derived(coreLimits());

  let draft = $state<BetStrategyType | null>(null);
  let opened = $state<BetStrategyType | null>(null);

  const dirty = $derived(!sameValue(draft, opened));
  // ! What it is called without a name of its own.
  const unnamed = $derived(
    draft
      ? strategyName({ ...draft, name: "" }, [...all.filter(({ id }) => id !== draft?.id), draft])
      : "",
  );

  $effect(() => {
    const given = strategy;

    untrack(() => {
      draft = given ? $state.snapshot(given) : null;
      opened = given ? $state.snapshot(given) : null;
    });
  });
</script>

{#snippet remove()}
  <TextButton
    label={t.confirm_remove()}
    icon={IconName.TRASH}
    variant={ButtonVariant.DANGER_OUTLINE}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={onremove}
  />
{/snippet}

<Dialog
  open={strategy !== null}
  title={known ? t.bets_edit_title() : t.bets_new()}
  wide={false}
  dismissible={true}
  {dirty}
  busy={false}
  closeLabel={t.common_close()}
  removal={known ? remove : undefined}
  {onclose}
>
  {#if draft}
    <div class="@container flex flex-col gap-4" data-strategy-dialog>
      <div class="grid gap-3 @md:grid-cols-2">
        <FormField id="strategy-name" label={t.virtual_name()} hint={t.bets_name_hint()}>
          <Input
            id="strategy-name"
            maxlength={limits.strategy_name_max_length}
            placeholder={unnamed}
            bind:value={draft.name}
          />
        </FormField>
        <FormField id="strategy-start" label={t.virtual_start()} hint={t.bets_start_hint()}>
          <Input
            id="strategy-start"
            type="number"
            min={limits.virtual_balance_min}
            max={limits.virtual_balance_max}
            value={draft.balance}
            onchange={(event) => {
              if (draft) {
                draft.balance = boundNumberInput(
                  event.currentTarget,
                  limits.virtual_balance_min,
                  limits.virtual_balance_max,
                );
              }
            }}
          />
        </FormField>
      </div>
      {#if known && played}
        <div>
          <TextButton
            label={t.virtual_restart()}
            icon={IconName.UNDO}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={onrestart}
          />
        </div>
      {/if}
      <PredictionOptions
        bind:predictions={draft.predictions}
        real={draft.real}
        id="strategy"
        strategyId={draft.id}
      />
    </div>
  {/if}
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    <TextButton
      label={t.common_save()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => {
        if (draft) {
          onsave({ ...$state.snapshot(draft), name: draft.name.trim() });
        }
      }}
    />
  {/snippet}
</Dialog>
