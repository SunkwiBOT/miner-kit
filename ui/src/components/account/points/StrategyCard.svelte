<script lang="ts">
  import { activeValue } from "../../../lib/accounts/predictions.utils";
  import { streamerView } from "../../../lib/accounts/streamer-view.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { formatPercent, number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import {
    netTone,
    signedPoints,
    STRATEGY_FIGURES,
    strategyLine,
    type StrategyEntryType,
    virtualFigures,
  } from "../../../lib/points/strategies";
  import { BetPoints, StrategySort } from "../../../lib/points/strategies.constants";
  import { nameText, pointsText, strong } from "../../../lib/text.utils";
  import Badge from "../../ui/Badge.svelte";
  import InfoTip from "../../ui/InfoTip.svelte";
  import Part from "../../ui/Part.svelte";
  import Parts from "../../ui/Parts.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Segmented from "../../ui/Segmented.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import Tip from "../../ui/Tip.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import BettingStopped from "./BettingStopped.svelte";
  import ChannelChips from "./ChannelChips.svelte";

  // ! One named strategy: what it does, with which points, on which channels, and what it won. Its
  // border is dashed while it spends nothing.
  type StrategyCardPropsType = {
    account: AccountSnapshotType;
    entry: StrategyEntryType;
    channelOf: (login: string) => ChannelType | undefined;
    onreal: (real: boolean) => void;
    ontoggle: (on: boolean) => void;
    onedit: () => void;
    onchannels: () => void;
    onleave: (login: string) => void;
  };

  let {
    account,
    entry,
    channelOf,
    onreal,
    ontoggle,
    onedit,
    onchannels,
    onleave,
  }: StrategyCardPropsType = $props();

  const { strategy, name, logins, result } = $derived(entry);
  const on = $derived(strategy.predictions.enabled);
  // ! Turned off in the channel list, where nothing is watched.
  const off = $derived(
    new Set(
      account.settings.channel_points.streamers
        .filter((streamer) => !streamer.enabled)
        .map(({ login }) => login),
    ),
  );
  const amount = (value: string): string => pointsText(value, logins[0]);
  const rate = $derived(result && STRATEGY_FIGURES[StrategySort.ROI](result));
  const virtual = $derived(virtualFigures(entry));
  const limit = $derived(strategy.real ? activeValue(strategy.predictions, "loss_limit") : null);
  const stopped = $derived(
    !strategy.real
      ? []
      : logins.flatMap((login) => {
          const loss = streamerView(account, login)?.bet_loss;

          return loss?.stopped_at ? [{ login, lost: loss.lost }] : [];
        }),
  );
</script>

{#snippet figure(label: string, value: string | null, tone?: string, hint?: string)}
  {#if value !== null}
    <div class="flex min-w-0 flex-col">
      <dt class="flex min-h-5 items-center gap-1 text-xs text-muted-foreground">
        {label}
        {#if hint}<InfoTip title={label} text={hint} />{/if}
      </dt>
      <dd class={["text-sm tabular-nums", tone]}><RichText text={value} /></dd>
    </div>
  {/if}
{/snippet}

{#snippet beside(login: string)}
  {#if off.has(login)}<Badge
      text={t.virtual_channel_off()}
      meaning={BadgeMeaning.OFF}
      icon={IconName.PAUSE}
      hint={t.virtual_channel_off_hint()}
    />{/if}
{/snippet}

<li
  class={["flex flex-col gap-3 rounded-lg border p-4", !strategy.real && "border-dashed"]}
  data-strategy={strategy.id}
  data-strategy-real={strategy.real}
  data-spotlight-item
>
  <div class="flex flex-wrap items-center gap-x-3 gap-y-2.5">
    <span class={["flex min-w-0 flex-1 flex-col gap-0.5 max-sm:basis-full", !on && "opacity-60"]}>
      <span class="flex min-w-0 flex-wrap items-center gap-2">
        <Tip text={nameText(name)} whenCut={true}>
          {#snippet children(props)}
            <span {...props} tabindex="-1" class="min-w-0 truncate text-sm font-semibold">
              {name}
            </span>
          {/snippet}
        </Tip>
        {#if !on}<Badge
            text={t.bets_off()}
            meaning={BadgeMeaning.OFF}
            icon={IconName.PAUSE}
            hint={t.bets_off_hint()}
          />{/if}
      </span>
      <Parts class="text-hint text-muted-foreground">
        {#each strategyLine(strategy) as part, index (index)}<Part>
            <RichText text={part} />
          </Part>{/each}
      </Parts>
    </span>
    <Segmented
      value={strategy.real ? BetPoints.REAL : BetPoints.VIRTUAL}
      label={t.bets_points()}
      asks
      options={[
        { value: BetPoints.VIRTUAL, label: t.bets_virtual() },
        { value: BetPoints.REAL, label: t.bets_real() },
      ]}
      onchange={(next) => onreal(next === BetPoints.REAL)}
    />
    <TextButton
      label={t.common_edit()}
      icon={IconName.EDIT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onedit}
    />
    <Toggle checked={on} disabled={false} label={t.virtual_enabled({ name })} onchange={ontoggle} />
  </div>
  <ChannelChips
    {logins}
    {channelOf}
    {beside}
    onremove={onleave}
    onmore={onchannels}
    title={t.account_points_streamers()}
  >
    <TextButton
      label={t.channel_points_add_title()}
      icon={IconName.PLUS}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onchannels}
    />
  </ChannelChips>
  {#if logins.length === 0}
    <p class="text-hint text-muted-foreground">{t.bets_no_channel()}</p>
  {/if}
  {#each stopped as { login, lost } (login)}
    <BettingStopped
      accountId={account.id}
      {login}
      {lost}
      {limit}
      channel={{
        name: channelOf(login)?.display_name ?? login,
        avatar: channelOf(login)?.avatar_url,
        channel: login,
      }}
    />
  {/each}
  <dl class="flex flex-wrap gap-x-8 gap-y-2" data-strategy-figures>
    {@render figure(
      strategy.real ? t.bets_net() : t.summary_virtual_net(),
      amount(signedPoints(result?.net ?? 0)),
      netTone(result?.net ?? 0),
    )}
    {#if !strategy.real && virtual.start > 0}
      {@render figure(t.virtual_start(), amount(number(virtual.start)))}
      {@render figure(t.virtual_balance(), amount(number(virtual.balance)))}
    {/if}
    {@render figure(
      t.summary_bets(),
      result && result.won + result.lost > 0
        ? t.summary_bets_count({
            won: strong(number(result.won)),
            total: strong(number(result.won + result.lost)),
          })
        : null,
    )}
    {@render figure(
      t.virtual_roi(),
      typeof rate === "number" ? strong(formatPercent(rate)) : null,
      undefined,
      t.virtual_roi_hint(),
    )}
    {@render figure(
      t.virtual_drawdown(),
      result && result.drawdown > 0 ? amount(number(-result.drawdown)) : null,
      undefined,
      t.virtual_drawdown_hint(),
    )}
  </dl>
</li>
