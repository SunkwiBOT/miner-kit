<script lang="ts">
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from "$lib/components/ui/table";
  import { exportBetsToFile } from "../../../lib/api/client";
  import { datedFileName } from "../../../lib/api/download";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { BetsShown } from "../../../lib/bindings/BetsShown";
  import { BetState } from "../../../lib/bindings/BetState";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { ExportFormat } from "../../../lib/bindings/ExportFormat";
  import type { StrategyBetType } from "../../../lib/bindings/StrategyBetType";
  import type { StrategyHistoryQueryType } from "../../../lib/bindings/StrategyHistoryQueryType";
  import { noBetReason } from "../../../lib/events/event-text.utils";
  import { number, odds } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { netTone, signedPoints, strategyName } from "../../../lib/points/strategies";
  import {
    ALL_BETS,
    BET_POINTS_PARAM,
    BetPoints,
    BETS_SHOWN_PARAM,
  } from "../../../lib/points/strategies.constants";
  import { StrategyHistoryFeed } from "../../../lib/points/strategy-history.svelte";
  import { openTab, showTab } from "../../../lib/state/router";
  import { RouteParam } from "../../../lib/state/routes.constants";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { failureToast, toast } from "../../../lib/state/toasts";
  import { code, personMarker, strong } from "../../../lib/text.utils";
  import { DAY_MS } from "../../../lib/time/time.constants";
  import { formatClock, formatDate, formatShortDateTime } from "../../../lib/time/time.utils";
  import {
    STATS_PERIOD_LABELS,
    STATS_PERIOD_PARAM,
    STATS_PERIODS,
  } from "../../stats/stats.constants";
  import Badge from "../../ui/Badge.svelte";
  import ChannelLink from "../../ui/ChannelLink.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import EmptyValue from "../../ui/EmptyValue.svelte";
  import ExportMenu from "../../ui/ExportMenu.svelte";
  import FailedState from "../../ui/FailedState.svelte";
  import Filter from "../../ui/Filter.svelte";
  import FilterBar from "../../ui/FilterBar.svelte";
  import LoadMoreSentinel from "../../ui/LoadMoreSentinel.svelte";
  import Panel from "../../ui/Panel.svelte";
  import Part from "../../ui/Part.svelte";
  import Parts from "../../ui/Parts.svelte";
  import PointsAmount from "../../ui/PointsAmount.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Segmented from "../../ui/Segmented.svelte";
  import Select from "../../ui/Select.svelte";
  import Value from "../../ui/Value.svelte";
  import { MenuAlign } from "../../ui/menu.constants";
  import { AvatarSize } from "../../ui/picture.constants";

  import SkipTotals from "./SkipTotals.svelte";

  // ! Every bet of the account's strategies, those with real points and those with virtual ones never
  // together; the paid back ones are counted apart.
  type StrategyHistoryPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
  };

  let { account, channelOf }: StrategyHistoryPropsType = $props();

  const TABLE_FROM_PX = 700;

  const strategies = $derived(account.settings.channel_points.strategies);
  const played = (real: boolean): boolean =>
    account.strategy_results.some((result) => result.real === real && result.bets > 0);
  const kind = $derived(
    openTab(
      BET_POINTS_PARAM,
      Object.values(BetPoints),
      played(true) || (!played(false) && strategies.some(({ real }) => real))
        ? BetPoints.REAL
        : BetPoints.VIRTUAL,
    ),
  );
  const real = $derived(kind === BetPoints.REAL);

  // ! One of the account's own values, or none: the address names it as it is.
  const oneOf = (param: RouteParam, values: string[]) => {
    const tabs = [ALL_BETS, ...values];

    return { group: { param, slugs: Object.fromEntries(tabs.map((tab) => [tab, tab])) }, tabs };
  };

  const strategyTabs = $derived(
    oneOf(
      RouteParam.STRATEGY,
      strategies.map(({ id }) => id),
    ),
  );
  const strategyId = $derived(openTab(strategyTabs.group, strategyTabs.tabs, ALL_BETS));
  const period = $derived(openTab(STATS_PERIOD_PARAM, STATS_PERIODS, 30));
  const shown = $derived(openTab(BETS_SHOWN_PARAM, Object.values(BetsShown), BetsShown.ALL));

  const feed = new StrategyHistoryFeed(() => query);
  const answer = $derived(feed.answer);
  const channelTabs = $derived(
    oneOf(RouteParam.CHANNEL, [
      ...new Set([
        ...(answer?.channels ?? []),
        ...account.settings.channel_points.streamers
          .filter((streamer) => streamer.strategies.length > 0)
          .map(({ login }) => login),
      ]),
    ]),
  );
  const channel = $derived(openTab(channelTabs.group, channelTabs.tabs, ALL_BETS));

  // ! From the day on, not the instant: the same filters stay one query.
  const since = $derived(
    new Date(Math.floor((Date.now() - period * DAY_MS) / DAY_MS) * DAY_MS).toISOString(),
  );
  const query = $derived<StrategyHistoryQueryType>({
    account_id: account.id,
    real,
    strategy_id: strategyId === ALL_BETS ? undefined : strategyId,
    channel: channel === ALL_BETS ? undefined : channel,
    since,
    shown,
  });

  const PERIODS = $derived(
    STATS_PERIODS.map((one) => ({ value: String(one), label: STATS_PERIOD_LABELS[one]() })),
  );

  const LOOKS: Record<BetState, { text: () => string; meaning: BadgeMeaning; icon: IconName }> = {
    [BetState.WON]: { text: t.bets_state_won, meaning: BadgeMeaning.DONE, icon: IconName.CHECK },
    [BetState.LOST]: { text: t.bets_state_lost, meaning: BadgeMeaning.ERROR, icon: IconName.X },
    [BetState.REFUNDED]: {
      text: t.bets_state_refunded,
      meaning: BadgeMeaning.LABEL,
      icon: IconName.UNDO,
    },
    [BetState.OPEN]: {
      text: t.campaigns_filter_in_progress,
      meaning: BadgeMeaning.PENDING,
      icon: IconName.CLOCK,
    },
    [BetState.UNKNOWN]: {
      text: t.bets_state_unknown,
      meaning: BadgeMeaning.ATTENTION,
      icon: IconName.HELP,
    },
    [BetState.UNBET]: {
      text: t.event_kind_prediction_skipped,
      meaning: BadgeMeaning.OFF,
      icon: IconName.MINUS,
    },
  };

  const totals = $derived(answer?.totals);

  const betKey = ({ strategy_id, prediction_id }: StrategyBetType): string =>
    `${strategy_id} ${prediction_id}`;

  const nameOf = (login: string): string => channelOf(login)?.display_name ?? login;
  const strategyOf = (id: string): string => {
    const strategy = strategies.find((one) => one.id === id);

    return strategy ? strategyName(strategy, strategies) : "";
  };

  let width = $state(0);
  let exporting = $state(false);

  const exportBets = async (format: ExportFormat): Promise<void> => {
    exporting = true;

    try {
      const result = await exportBetsToFile(
        { ...query, format },
        datedFileName("bets", format.toLowerCase()),
      );

      if (!result) {
        return;
      }

      if (result.bets === 0) {
        toast(ToastKind.INFO, t.bets_history_empty());
      } else if (result.truncated) {
        toast(ToastKind.INFO, t.predictions_export_truncated_title(), {
          description: t.bets_export_truncated({ count: strong(number(result.bets)) }),
        });
      }

      if (result.path) {
        toast(ToastKind.SUCCESS, t.export_csv_saved(), {
          description: t.export_saved_to({ path: code(result.path) }),
        });
      }
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      exporting = false;
    }
  };
</script>

{#snippet figure(label: string, body: import("svelte").Snippet, tone?: string)}
  <div class="flex min-w-0 flex-col gap-0.5">
    <dt class="text-xs text-muted-foreground">{label}</dt>
    <dd class={["text-base", tone]}>{@render body()}</dd>
  </div>
{/snippet}

{#snippet netFigure()}<PointsAmount
    text={signedPoints(totals?.net ?? 0)}
    login={undefined}
  />{/snippet}
{#snippet wonFigure()}<RichText
    text={t.summary_bets_count({
      won: strong(number(totals?.won ?? 0)),
      total: strong(number((totals?.won ?? 0) + (totals?.lost ?? 0))),
    })}
  />{/snippet}
{#snippet refundedFigure()}<Value text={number(totals?.refunded ?? 0)} />{/snippet}
{#snippet stakedFigure()}<PointsAmount
    text={number(totals?.staked ?? 0)}
    login={undefined}
  />{/snippet}

{#snippet state(bet: StrategyBetType)}
  {@const look = LOOKS[bet.state]}
  <Badge text={look.text()} meaning={look.meaning} icon={look.icon} />
{/snippet}

{#snippet gain(bet: StrategyBetType)}
  {#if bet.state === BetState.REFUNDED}
    <span class="text-muted-foreground">
      <RichText text={t.bets_stake_back({ amount: strong(number(0)) })} />
    </span>
  {:else if bet.net === undefined}
    <EmptyValue />
  {:else}
    <span class={netTone(bet.net)}>
      <PointsAmount text={signedPoints(bet.net)} login={bet.channel} />
    </span>
  {/if}
{/snippet}

{#snippet line(bet: StrategyBetType)}
  {@const reason = bet.no_bet && noBetReason(bet.no_bet, bet.channel)}
  {#if reason}
    <RichText text={t.ev_no_bet_short({ reason })} />
  {:else if bet.pick && bet.odds}
    <RichText text={t.bets_pick({ pick: strong(bet.pick), odds: strong(odds(bet.odds)) })} />
  {:else if bet.pick}
    <RichText text={strong(bet.pick)} />
  {/if}
{/snippet}

{#snippet title(bet: StrategyBetType)}
  <span class={["break-words", bet.title ? "font-semibold text-foreground" : "italic"]}>
    {bet.title ?? t.bets_title_unknown()}
  </span>
{/snippet}

<Panel
  title={real ? t.bets_history_real() : t.bets_history_virtual()}
  description={real ? t.bets_history_real_hint() : t.virtual_safe()}
>
  {#snippet actions()}
    <Segmented
      value={kind}
      label={t.bets_points()}
      options={[
        { value: BetPoints.VIRTUAL, label: t.bets_virtual() },
        { value: BetPoints.REAL, label: t.bets_real() },
      ]}
      onchange={(next) => showTab(BET_POINTS_PARAM, next)}
    />
  {/snippet}
  <div class="flex flex-col gap-4" data-bet-history={kind}>
    <dl
      class={[
        "grid grid-cols-2 gap-x-4 gap-y-3 rounded-lg border px-4 py-3 md:grid-cols-4",
        !real && "border-dashed",
      ]}
      data-bet-totals
    >
      {@render figure(
        real ? t.bets_net() : t.summary_virtual_net(),
        netFigure,
        netTone(totals?.net ?? 0),
      )}
      {@render figure(t.summary_bets(), wonFigure)}
      {@render figure(t.bets_refunded_apart(), refundedFigure)}
      {@render figure(t.bets_staked(), stakedFigure)}
    </dl>
    <FilterBar>
      {#snippet filters()}
        <Filter>
          <Select
            value={strategyId}
            options={[
              { value: ALL_BETS, label: t.bets_all_strategies() },
              ...strategies.map((strategy) => ({
                value: strategy.id,
                label: strategyName(strategy, strategies),
              })),
            ]}
            label={t.streamer_predictions_strategy()}
            align={MenuAlign.LEFT}
            onchange={(next) => showTab(strategyTabs.group, next)}
          />
        </Filter>
        <Filter>
          <Select
            value={channel}
            options={[
              { value: ALL_BETS, label: t.bets_all_channels() },
              ...channelTabs.tabs
                .filter((login) => login !== ALL_BETS)
                .map((login) => ({
                  value: login,
                  label: nameOf(login),
                  image: channelOf(login)?.avatar_url,
                  names: [login],
                })),
            ]}
            label={t.journal_col_channel()}
            channelShape={true}
            searchable={true}
            align={MenuAlign.LEFT}
            onchange={(next) => showTab(channelTabs.group, next)}
          />
        </Filter>
        <Filter>
          <Select
            value={String(period)}
            options={PERIODS}
            label={t.stats_period_label()}
            align={MenuAlign.LEFT}
            onchange={(next) => {
              const wanted = STATS_PERIODS.find((one) => String(one) === next);

              if (wanted) {
                showTab(STATS_PERIOD_PARAM, wanted);
              }
            }}
          />
        </Filter>
      {/snippet}
      {#snippet actions()}
        <ExportMenu
          label={t.bets_export}
          jsonHint={t.bets_export_json_hint}
          busy={exporting}
          onexport={exportBets}
        />
      {/snippet}
    </FilterBar>
    <div class="min-w-0">
      <Segmented
        value={shown}
        label={t.bets_col_result()}
        options={[
          { value: BetsShown.ALL, label: t.catalogue_filter_all(), count: totals?.bets ?? 0 },
          { value: BetsShown.WON, label: t.bets_shown_won(), count: totals?.won ?? 0 },
          { value: BetsShown.LOST, label: t.bets_shown_lost(), count: totals?.lost ?? 0 },
          {
            value: BetsShown.REFUNDED,
            label: t.bets_shown_refunded(),
            count: totals?.refunded ?? 0,
          },
          {
            value: BetsShown.UNBET,
            label: t.event_kind_prediction_skipped(),
            count: totals?.unbet ?? 0,
          },
        ]}
        onchange={(next) => showTab(BETS_SHOWN_PARAM, next)}
      />
    </div>
    {#if shown === BetsShown.UNBET && answer && answer.skips.length > 0}
      <SkipTotals skips={answer.skips} login={channel === ALL_BETS ? undefined : channel} />
    {/if}
    <div bind:clientWidth={width}>
      {#if feed.problem && feed.bets.length === 0}
        <FailedState
          title={t.history_load_failed()}
          code={feed.problem}
          onretry={() => void feed.refresh()}
        />
      {:else if answer && feed.bets.length === 0}
        <EmptyState text={t.bets_history_empty()} icon={IconName.HISTORY} />
      {:else if width >= TABLE_FROM_PX}
        <Table class="text-hint">
          <TableHeader>
            <TableRow class="hover:bg-transparent">
              <TableHead class="pl-0">{t.journal_col_time()}</TableHead>
              <TableHead class="w-full">{t.bets_col_prediction()}</TableHead>
              <TableHead>{t.journal_col_channel()}</TableHead>
              <TableHead>{t.streamer_predictions_strategy()}</TableHead>
              <TableHead>{t.bets_col_result()}</TableHead>
              <TableHead class="text-right">{t.bets_col_stake()}</TableHead>
              <TableHead class="pr-0 text-right">{t.bets_col_gain()}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each feed.bets as bet (betKey(bet))}
              <TableRow data-bet={bet.state}>
                <TableCell class="pl-0 text-xs text-muted-foreground tabular-nums">
                  <time datetime={bet.at} class="flex flex-col">
                    <Value text={formatDate(bet.at, true)} />
                    <Value text={formatClock(bet.at)} />
                  </time>
                </TableCell>
                <TableCell class="max-w-0 whitespace-normal">
                  <span class="flex flex-col gap-0.5">
                    {@render title(bet)}
                    <span class="text-xs text-muted-foreground">{@render line(bet)}</span>
                  </span>
                </TableCell>
                <TableCell>
                  <ChannelLink
                    login={bet.channel}
                    name={nameOf(bet.channel)}
                    avatar={channelOf(bet.channel)?.avatar_url}
                    size={AvatarSize.XS}
                  />
                </TableCell>
                <TableCell class="font-semibold">{strategyOf(bet.strategy_id)}</TableCell>
                <TableCell>{@render state(bet)}</TableCell>
                <TableCell class="text-right tabular-nums">
                  {#if bet.stake !== undefined}<PointsAmount
                      text={number(bet.stake)}
                      login={bet.channel}
                    />{:else}<EmptyValue />{/if}
                </TableCell>
                <TableCell class="pr-0 text-right tabular-nums">{@render gain(bet)}</TableCell>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      {:else}
        <ul class="m-0 flex list-none flex-col divide-y p-0 text-hint">
          {#each feed.bets as bet (betKey(bet))}
            <li class="flex flex-col gap-1.5 py-3" data-bet={bet.state}>
              <span class="flex items-start justify-between gap-3">
                {@render title(bet)}
                <span class="shrink-0">{@render state(bet)}</span>
              </span>
              <span class="text-muted-foreground">{@render line(bet)}</span>
              {#if bet.stake !== undefined}
                <span class="flex flex-wrap items-center gap-x-4 gap-y-1">
                  <span class="inline-flex items-center gap-1.5">
                    <span class="text-muted-foreground">{t.bets_col_stake()}</span>
                    <PointsAmount text={number(bet.stake)} login={bet.channel} />
                  </span>
                  <span class="inline-flex items-center gap-1.5">
                    <span class="text-muted-foreground">{t.bets_col_gain()}</span>
                    {@render gain(bet)}
                  </span>
                </span>
              {/if}
              <Parts class="text-xs text-muted-foreground">
                <Part class="tabular-nums"><Value text={formatShortDateTime(bet.at)} /></Part><Part>
                  <RichText
                    text={personMarker(0)}
                    people={[
                      {
                        name: nameOf(bet.channel),
                        avatar: channelOf(bet.channel)?.avatar_url,
                        channel: bet.channel,
                      },
                    ]}
                  />
                </Part><Part><RichText text={strong(strategyOf(bet.strategy_id))} /></Part>
              </Parts>
            </li>
          {/each}
        </ul>
      {/if}
      {#if feed.bets.length > 0}
        <LoadMoreSentinel
          label={t.history_load_more()}
          busy={feed.loadingMore}
          more={answer?.more ?? false}
          onmore={feed.loadMore}
        />
      {/if}
    </div>
  </div>
</Panel>
