<script lang="ts">
  import type { Snippet } from "svelte";

  import type { AccountSettingsType } from "../../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { BetStrategyType } from "../../../lib/bindings/BetStrategyType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { CommandName } from "../../../lib/bindings/CommandName";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import { listAll, number, peopleMarkers } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { isLive } from "../../../lib/channels/channels.svelte";
  import {
    applyStrategy,
    fullOfVirtual,
    newStrategy,
    realStrategyOf,
    removeStrategy,
    saveEdited,
    saveStrategy,
    setStrategyChannels,
    setStrategyReal,
    sortStrategies,
    strategyEntries,
    strategyName,
    takenBy,
    virtualStrategiesOf,
    type StrategyEntryType,
  } from "../../../lib/points/strategies";
  import {
    BETS_VIEW_PARAM,
    BetsView,
    STRATEGY_SORT_PARAM,
    StrategySort,
  } from "../../../lib/points/strategies.constants";
  import { updateAccountSettings } from "../../../lib/state/account-settings.svelte";
  import { app } from "../../../lib/state/app.svelte";
  import { changedWhenSaved, strategyChange } from "../../../lib/state/bulk.svelte";
  import { coreLimits } from "../../../lib/state/limits";
  import { openTab, showTab } from "../../../lib/state/router";
  import { run } from "../../../lib/state/session";
  import { ChangeKind, ToastKind } from "../../../lib/state/state.constants";
  import { toast } from "../../../lib/state/toasts";
  import { strong, type TextPersonType } from "../../../lib/text.utils";
  import type { CheckItemType } from "../../ui/CheckList.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import FirstSteps from "../../ui/FirstSteps.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Segmented from "../../ui/Segmented.svelte";
  import Select from "../../ui/Select.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import ChannelsDialog from "./ChannelsDialog.svelte";
  import StrategyCard from "./StrategyCard.svelte";
  import StrategyDialog from "./StrategyDialog.svelte";
  import StrategyHistory from "./StrategyHistory.svelte";

  // ! The account's named strategies and what they did. `channels`: those one can bet on;
  // `noChannel`: what to do first without any.
  type BetsTabPropsType = {
    account: AccountSnapshotType;
    channels: StreamerSettingsType[];
    channelOf: (login: string) => ChannelType | undefined;
    noChannel: Snippet;
  };

  let { account, channels, channelOf, noChannel }: BetsTabPropsType = $props();

  const points = $derived(account.settings.channel_points);
  const view = $derived(openTab(BETS_VIEW_PARAM, Object.values(BetsView), BetsView.SETTINGS));
  const sort = $derived(
    openTab(STRATEGY_SORT_PARAM, Object.values(StrategySort), StrategySort.NET),
  );
  const entries = $derived(sortStrategies(strategyEntries(account), sort));
  const maximum = $derived(coreLimits().virtual_strategies_max);
  const bets = $derived(account.strategy_results.reduce((sum, result) => sum + result.bets, 0));

  const SORTS = $derived([
    { value: StrategySort.NET, label: t.bets_net() },
    { value: StrategySort.ROI, label: t.virtual_roi() },
    { value: StrategySort.WIN_RATE, label: t.summary_bets() },
    { value: StrategySort.BETS, label: t.virtual_bets() },
    { value: StrategySort.DRAWDOWN, label: t.virtual_sort_drawdown() },
  ]);

  const nameOf = (login: string): string => channelOf(login)?.display_name ?? login;
  const personOf = (login: string): TextPersonType => ({
    name: nameOf(login),
    avatar: channelOf(login)?.avatar_url,
    channel: login,
  });

  let editing = $state<{ strategy: BetStrategyType; known: boolean } | null>(null);
  let choosing = $state<StrategyEntryType | null>(null);
  // ! What waits for the user's word before real points are bet.
  let spending = $state<{ entry: StrategyEntryType; turnOn: boolean } | null>(null);
  let removing = $state<StrategyEntryType | null>(null);
  let restarting = $state<StrategyEntryType | null>(null);
  let restartBusy = $state(false);

  const taken = $derived(spending ? takenBy(points, spending.entry.strategy.id) : []);

  const change = (
    kind: ChangeKind.STRATEGY_SAVED | ChangeKind.STRATEGY_REMOVED,
    name: string,
    id: string,
    apply: (settings: AccountSettingsType) => void,
  ): void => {
    // ! Another account takes the strategy as it stands after the change, with the channels both
    // have.
    const replay = (settings: AccountSettingsType): void => {
      const saved = account.settings.channel_points.strategies.find((one) => one.id === id);

      if (saved) {
        applyStrategy(
          settings,
          $state.snapshot(saved),
          account.settings.channel_points.streamers
            .filter(({ strategies }) => strategies.includes(id))
            .map(({ login }) => login),
        );
      }
    };

    void changedWhenSaved(
      updateAccountSettings(account.id, apply),
      account.id,
      strategyChange(kind, name),
      replay,
    );
  };

  const makeReal = (entry: StrategyEntryType, turnOn: boolean): void =>
    change(ChangeKind.STRATEGY_SAVED, entry.name, entry.strategy.id, (settings) => {
      const { id } = entry.strategy;

      setStrategyReal(settings, id, true);

      const strategy = settings.channel_points.strategies.find((one) => one.id === id);

      if (strategy && turnOn) {
        strategy.predictions.enabled = true;
      }
    });

  const setReal = (entry: StrategyEntryType, real: boolean): void => {
    const { id } = entry.strategy;

    if (real) {
      spending = { entry, turnOn: false };

      return;
    }

    const full = fullOfVirtual(points, id, maximum);

    if (full.logins.length > 0 || full.toCome) {
      const toCome = t.follow_sync_options();

      toast(ToastKind.ERROR, t.bets_virtual_full_title(), {
        description: t.bets_virtual_full({
          maximum: strong(number(maximum)),
          channels: listAll([
            ...(full.logins.length > 0 ? [peopleMarkers(0, full.logins.length)] : []),
            ...(full.toCome ? [strong(toCome)] : []),
          ]),
        }),
        people: full.logins.map(personOf),
      });

      return;
    }

    change(ChangeKind.STRATEGY_SAVED, entry.name, id, (settings) =>
      setStrategyReal(settings, id, false),
    );
  };

  const setOn = (entry: StrategyEntryType, on: boolean): void => {
    if (on && entry.strategy.real) {
      spending = { entry, turnOn: true };

      return;
    }

    change(ChangeKind.STRATEGY_SAVED, entry.name, entry.strategy.id, (settings) => {
      const strategy = settings.channel_points.strategies.find(
        ({ id }) => id === entry.strategy.id,
      );

      if (strategy) {
        strategy.predictions.enabled = on;
      }
    });
  };

  const setChannels = (entry: StrategyEntryType, logins: string[]): void =>
    change(ChangeKind.STRATEGY_SAVED, entry.name, entry.strategy.id, (settings) =>
      setStrategyChannels(settings, entry.strategy.id, new Set(logins)),
    );

  const save = (strategy: BetStrategyType): void => {
    const known = editing?.known ?? false;

    editing = null;
    change(
      ChangeKind.STRATEGY_SAVED,
      strategyName(strategy, [
        ...points.strategies.filter(({ id }) => id !== strategy.id),
        strategy,
      ]),
      strategy.id,
      (settings) => (known ? saveEdited : saveStrategy)(settings, strategy),
    );

    // ! A strategy bets nowhere until it has channels: they are asked at once.
    if (!known && channels.length > 0) {
      choosing = {
        strategy,
        name: strategyName(strategy, [strategy]),
        logins: [],
        result: undefined,
      };
    }
  };

  const startNew = (): void => {
    if (app.snapshot) {
      editing = { strategy: newStrategy($state.snapshot(app.snapshot.new_strategy)), known: false };
    }
  };

  const restart = async (): Promise<void> => {
    if (!restarting) {
      return;
    }

    restartBusy = true;

    if (
      await run({
        command: CommandName.RESTART_VIRTUAL_STRATEGY,
        account_id: account.id,
        strategy_id: restarting.strategy.id,
      })
    ) {
      restarting = null;
    }

    restartBusy = false;
  };

  // ! Every channel of the list, why one cannot be ticked, and which strategy it would leave.
  const choices = $derived.by((): CheckItemType[] => {
    const chosen = choosing?.strategy;

    if (!chosen) {
      return [];
    }

    return channels.map((streamer): CheckItemType => {
      const { login } = streamer;
      const other = realStrategyOf(points, streamer);
      const full =
        !chosen.real &&
        virtualStrategiesOf(points, streamer).filter(({ id }) => id !== chosen.id).length >=
          maximum;
      const hint = full
        ? t.virtual_add_maximum({ maximum: strong(number(maximum)) })
        : chosen.real && other && other.id !== chosen.id
          ? t.bets_channel_moves({ name: strong(strategyName(other, points.strategies)) })
          : "";

      return {
        value: login,
        label: nameOf(login),
        image: channelOf(login)?.avatar_url,
        hint,
        channel: { live: isLive(login) },
        disabled: full,
      };
    });
  });
</script>

{#snippet add()}
  <TextButton
    label={t.bets_new()}
    icon={IconName.PLUS}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={startNew}
  />
{/snippet}

<div class="flex flex-col gap-4" data-bets-tab>
  <Segmented
    value={view}
    label={t.bets_tab()}
    onchange={(next) => showTab(BETS_VIEW_PARAM, next)}
    options={[
      { value: BetsView.SETTINGS, label: t.bets_view_settings(), icon: IconName.SETTINGS },
      {
        value: BetsView.HISTORY,
        label: t.bets_view_history(),
        icon: IconName.HISTORY,
        count: bets,
      },
    ]}
  />
  {#if view === BetsView.HISTORY}
    <StrategyHistory {account} {channelOf} />
  {:else if entries.length === 0}
    <FirstSteps
      title={t.virtual_first_title()}
      text={t.virtual_first_text()}
      steps={[
        channels.length === 0
          ? {
              icon: IconName.PLUS,
              title: t.channel_points_add_title(),
              text: t.points_first_add(),
              action: noChannel,
            }
          : {
              icon: IconName.PLUS,
              title: t.bets_new(),
              text: t.bets_first_add(),
              action: add,
            },
        {
          icon: IconName.CHART,
          title: t.virtual_first_compare_title(),
          text: t.virtual_first_compare(),
        },
      ]}
    />
  {:else}
    <Panel title={t.bets_title()} count={entries.length} description={t.bets_hint()}>
      {#snippet actions()}{@render add()}{/snippet}
      {#if entries.length > 1}
        <!-- ! A way to look at the list, right above it. -->
        <div class="mb-3 flex items-center gap-2 max-sm:flex-wrap" data-strategy-sort>
          <span class="text-hint text-muted-foreground" aria-hidden="true">{t.virtual_sort()}</span>
          <span class="w-56 max-sm:w-full">
            <Select
              value={sort}
              options={SORTS}
              label={t.virtual_sort()}
              align={MenuAlign.LEFT}
              onchange={(next) => showTab(STRATEGY_SORT_PARAM, next)}
            />
          </span>
        </div>
      {/if}
      <ul class="m-0 flex list-none flex-col gap-3 p-0" data-strategies>
        {#each entries as entry (entry.strategy.id)}
          <StrategyCard
            {account}
            {entry}
            {channelOf}
            onreal={(real) => setReal(entry, real)}
            ontoggle={(on) => setOn(entry, on)}
            onedit={() => (editing = { strategy: entry.strategy, known: true })}
            onchannels={() => (choosing = entry)}
            onleave={(login) =>
              setChannels(
                entry,
                entry.logins.filter((one) => one !== login),
              )}
          />
        {/each}
      </ul>
    </Panel>
  {/if}
</div>

<StrategyDialog
  strategy={editing?.strategy ?? null}
  all={points.strategies}
  known={editing?.known ?? false}
  played={account.strategy_results.some(
    (result) => result.strategy_id === editing?.strategy.id && !result.real && result.bets > 0,
  )}
  onsave={save}
  onrestart={() => {
    restarting = entries.find(({ strategy }) => strategy.id === editing?.strategy.id) ?? null;
    editing = null;
  }}
  onremove={() => {
    removing = entries.find(({ strategy }) => strategy.id === editing?.strategy.id) ?? null;
    editing = null;
  }}
  onclose={() => (editing = null)}
/>

<ChannelsDialog
  open={choosing !== null}
  title={t.account_points_streamers()}
  text={t.bets_channels_hint({ name: strong(choosing?.name ?? "") })}
  items={choices}
  chosen={choosing?.logins ?? []}
  onsave={(logins) => {
    if (choosing) {
      setChannels(choosing, logins);
    }
  }}
  onclose={() => (choosing = null)}
/>

{#snippet moved()}
  {#if taken.length > 0}
    <p class="text-hint text-muted-foreground" data-strategy-moves>
      <RichText
        text={t.bets_real_moves({ channels: peopleMarkers(0, taken.length) })}
        people={taken.map(({ login }) => personOf(login))}
      />
    </p>
  {:else if spending?.entry.logins.length === 0}
    <p class="text-hint text-muted-foreground">{t.bets_no_channel()}</p>
  {/if}
{/snippet}

<ConfirmDialog
  open={spending !== null}
  title={t.bets_real_title()}
  text={`${t.bets_real_text({ name: strong(spending?.entry.name ?? "") })} ${t.streamer_predictions_warning()}`}
  confirmLabel={t.bets_real_confirm()}
  busyLabel={t.bets_real_confirm()}
  confirmIcon={IconName.CHECK}
  confirmVariant={ButtonVariant.PRIMARY}
  busy={false}
  extra={moved}
  onconfirm={() => {
    if (spending) {
      makeReal(spending.entry, spending.turnOn);
    }

    spending = null;
  }}
  oncancel={() => (spending = null)}
/>

<ConfirmDialog
  open={removing !== null}
  title={t.virtual_remove_title()}
  text={t.bets_remove_text({ name: strong(removing?.name ?? "") })}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    if (removing) {
      const { id } = removing.strategy;

      change(ChangeKind.STRATEGY_REMOVED, removing.name, id, (settings) =>
        removeStrategy(settings, id),
      );
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>

<ConfirmDialog
  open={restarting !== null}
  title={t.virtual_restart_title()}
  text={t.virtual_restart_text({ name: strong(restarting?.name ?? "") })}
  confirmLabel={t.virtual_restart()}
  busyLabel={t.virtual_restarting()}
  confirmIcon={IconName.UNDO}
  confirmVariant={ButtonVariant.PRIMARY}
  busy={restartBusy}
  onconfirm={() => void restart()}
  oncancel={() => (restarting = null)}
/>
