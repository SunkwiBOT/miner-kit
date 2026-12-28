<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";

  import { streamerExcluded } from "../../../lib/accounts/exclusions.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { revealRow } from "../../../lib/state/row-lists";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import { noBetReason } from "../../../lib/events/event-text.utils";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import {
    sortVirtual,
    virtualEntries,
    virtualFigures,
    type VirtualEntryType,
  } from "../../../lib/points/virtual-strategies";
  import {
    SORTED_FIGURES,
    VIRTUAL_SORT_PARAM,
    VirtualFigure,
    VirtualSort,
    type VirtualStartType,
  } from "../../../lib/points/virtual-strategies.constants";
  import { matchesSearch, normalizeSearch } from "../../../lib/search/search.utils";
  import { updateAccountSettings } from "../../../lib/state/account-settings.svelte";
  import { announceChange, streamerChange } from "../../../lib/state/bulk.svelte";
  import { coreLimits } from "../../../lib/state/limits";
  import { openTab, showTab } from "../../../lib/state/router";
  import { ChangeKind } from "../../../lib/state/state.constants";
  import { accountPerson, nameText, personMarker, strong } from "../../../lib/text.utils";
  import { channelUrl } from "../../../platform/links";
  import AddPicker from "../../ui/AddPicker.svelte";
  import Badge from "../../ui/Badge.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import FirstSteps from "../../ui/FirstSteps.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import LinkPair from "../../ui/LinkPair.svelte";
  import LinkTwin from "../../ui/LinkTwin.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Select from "../../ui/Select.svelte";
  import TextLink from "../../ui/TextLink.svelte";
  import Tip from "../../ui/Tip.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import VirtualList from "../../ui/VirtualList.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import { AvatarSize } from "../../ui/picture.constants";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "../../ui/ui.constants";
  import { ListSize } from "../../ui/virtual-list.constants";
  import VirtualFigures from "./VirtualFigures.svelte";
  import VirtualRestart, { type VirtualTargetType } from "./VirtualRestart.svelte";

  // ! Every virtual strategy of the account, the best first. `channels`: those a new one can be
  // for; `noChannel`: what to do first without any. `onopen` opens a channel's options on one.
  type VirtualBoardPropsType = {
    account: AccountSnapshotType;
    channels: StreamerSettingsType[];
    channelOf: (login: string) => ChannelType | undefined;
    noChannel: Snippet;
    onopen: (login: string, start: VirtualStartType) => void;
  };

  let { account, channels, channelOf, noChannel, onopen }: VirtualBoardPropsType = $props();

  const STRATEGY_ROW_ESTIMATE_PX = 128;

  const sort = $derived(openTab(VIRTUAL_SORT_PARAM, Object.values(VirtualSort), VirtualSort.NET));
  const entries = $derived(sortVirtual(virtualEntries(account), sort));
  const maximum = $derived(coreLimits().virtual_strategies_max);

  let restarting = $state<VirtualTargetType | null>(null);
  let restarted = $state<string | null>(null);

  const follow = async (id: string): Promise<void> => {
    await tick();

    if (document.activeElement && document.activeElement !== document.body) {
      return;
    }

    revealRow(id);
    await tick();
    document
      .querySelector<HTMLElement>(
        `[data-virtual-row="${CSS.escape(id)}"] [data-virtual-actions] button[aria-disabled]`,
      )
      ?.focus();
  };

  // ! Started again, a strategy goes to the end of the list: the keyboard follows it there.
  $effect(() => {
    const id = restarted;

    if (id !== null && entries.some((one) => one.strategy.id === id && one.result?.bets === 0)) {
      untrack(() => {
        restarted = null;
        void follow(id);
      });
    }
  });

  const SORTS = $derived([
    { value: VirtualSort.NET, label: t.virtual_net() },
    { value: VirtualSort.ROI, label: t.virtual_roi() },
    { value: VirtualSort.WIN_RATE, label: t.virtual_win_rate() },
    { value: VirtualSort.BETS, label: t.virtual_bets() },
    { value: VirtualSort.DRAWDOWN, label: t.virtual_sort_drawdown() },
  ]);

  const nameOf = (login: string): string => channelOf(login)?.display_name ?? login;

  const offers = (query: string): StreamerSettingsType[] => {
    const needle = normalizeSearch(query);

    return channels.filter(({ login }) =>
      [login, nameOf(login)].some((name) => matchesSearch(name, needle)),
    );
  };

  const countText = ({ virtual_strategies: { length } }: StreamerSettingsType): string[] =>
    length === 0
      ? []
      : [
          t.virtual_already({
            count: length,
            formattedCount: strong(number(length)),
            maximum: strong(number(maximum)),
          }),
        ];

  // ! Saved at once. The strategies stay the channel's own: nothing to apply to other accounts.
  const setOn = async ({ login, strategy }: VirtualEntryType, on: boolean): Promise<void> => {
    const saved = await updateAccountSettings(account.id, (settings) => {
      const target = settings.channel_points.streamers
        .find((streamer) => streamer.login === login)
        ?.virtual_strategies.find((one) => one.id === strategy.id);

      if (target) {
        target.predictions.enabled = on;
      }
    });

    if (saved) {
      announceChange(
        [account.id],
        streamerChange(ChangeKind.STREAMER_EDITED, {
          avatar: channelOf(login)?.avatar_url,
          name: nameOf(login),
          channel: login,
        }),
      );
    }
  };
</script>

{#snippet add()}
  <AddPicker
    label={t.virtual_add()}
    placeholder={t.channel_points_search()}
    description={t.virtual_add_channel_text({ account: personMarker(0) })}
    people={[accountPerson(account)]}
    remote={false}
    {offers}
    key={(streamer) => streamer.login}
    name={(streamer) => nameOf(streamer.login)}
    taken={() => false}
    refused={(streamer) =>
      streamer.virtual_strategies.length >= maximum
        ? t.virtual_add_maximum({ maximum: strong(number(maximum)) })
        : null}
    details={countText}
    lead={channelLead}
    onpick={(streamer) => onopen(streamer.login, { id: null })}
  />
{/snippet}

{#snippet channelLead(streamer: StreamerSettingsType)}
  <ChannelAvatar
    url={channelOf(streamer.login)?.avatar_url}
    name={nameOf(streamer.login)}
    size={AvatarSize.MD}
    live={false}
  />
{/snippet}

{#snippet row(entry: VirtualEntryType, index: number)}
  {@const { login, channelOn, strategy, result } = entry}
  {@const excluded = streamerExcluded(account, login)}
  {@const on = strategy.predictions.enabled && channelOn && !excluded}
  {@const target = { url: channelUrl(login) }}
  {@const reason = on && result?.last_skip && noBetReason(result.last_skip, login)}
  <li
    class={["@container border-b last:border-b-0", ROW_SURFACE_CLASSES, ROW_HOVER_CLASSES]}
    data-virtual-row={strategy.id}
    data-spotlight-item
  >
    <div class="flex flex-col gap-2.5 px-3 py-3">
      <div class="flex min-w-0 items-center gap-3">
        <span class="min-w-[2ch] shrink-0 text-right text-xs text-muted-foreground tabular-nums">
          {number(index + 1)}
        </span>
        <LinkPair>
          <span class={["inline-flex transition", !on && "opacity-50 grayscale"]}>
            <LinkTwin {target} live={false}>
              <ChannelAvatar
                url={channelOf(login)?.avatar_url}
                name={nameOf(login)}
                size={AvatarSize.LG}
                live={false}
              />
            </LinkTwin>
          </span>
          <span
            class={[
              "flex min-w-0 flex-1 flex-col items-start gap-0.5 transition",
              !on && "opacity-60",
            ]}
          >
            <Tip text={nameText(strategy.name)} whenCut={true}>
              {#snippet children(props)}
                <span {...props} tabindex="-1" class="max-w-full truncate text-sm font-semibold">
                  {strategy.name}
                </span>
              {/snippet}
            </Tip>
            <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
              <TextLink
                text={nameOf(login)}
                target={{ ...target, mark: LinkMark.END }}
                size={LinkSize.SM}
              />
              {#if excluded}
                <Badge
                  text={t.streamer_excluded()}
                  meaning={BadgeMeaning.ATTENTION}
                  icon={IconName.OCTAGON_X}
                  hint={t.streamer_excluded_hint()}
                />
              {:else if !channelOn}
                <Badge
                  text={t.virtual_channel_off()}
                  meaning={BadgeMeaning.OFF}
                  icon={IconName.PAUSE}
                  hint={t.virtual_channel_off_hint()}
                />
              {/if}
            </span>
          </span>
        </LinkPair>
        <span class="flex shrink-0 items-center gap-1.5" data-virtual-actions>
          <Toggle
            checked={strategy.predictions.enabled}
            disabled={false}
            label={t.virtual_enabled({ name: strategy.name })}
            onchange={(next) => void setOn(entry, next)}
          />
          <IconButton
            icon={IconName.UNDO}
            label={t.virtual_restart_named({ name: strategy.name })}
            tooltip={t.virtual_restart()}
            busy={false}
            disabled={false}
            reason={result && result.bets > 0 ? undefined : t.virtual_no_bet()}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            onclick={() => (restarting = { login, strategy })}
          />
          <IconButton
            icon={IconName.EDIT}
            label={t.virtual_edit_named({ name: strategy.name })}
            tooltip={t.common_edit()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            onclick={() => onopen(login, { id: strategy.id })}
          />
        </span>
      </div>
      {#if result}
        <VirtualFigures
          figures={virtualFigures(result, login).filter(({ key }) => key !== VirtualFigure.BALANCE)}
          sorted={SORTED_FIGURES[sort]}
          class="@2xl:grid-cols-5 @2xl:pl-9"
        />
      {/if}
      {#if reason}
        <p class="text-hint text-muted-foreground @2xl:pl-9" data-virtual-reason>
          <RichText text={t.virtual_last_skip({ reason })} />
        </p>
      {/if}
    </div>
  </li>
{/snippet}

{#if entries.length === 0}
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
            title: t.virtual_add(),
            text: t.virtual_first_add(),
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
  <Panel title={t.virtual_title()} count={entries.length} description={t.virtual_board_hint()}>
    {#snippet actions()}{@render add()}{/snippet}
    {#if entries.length > 1}
      <!-- ! A way to look at the list, right above it. -->
      <div class="mb-3 flex items-center gap-2 max-sm:flex-wrap" data-virtual-sort>
        <span class="text-hint text-muted-foreground" aria-hidden="true">{t.virtual_sort()}</span>
        <span class="w-56 max-sm:w-full">
          <Select
            value={sort}
            options={SORTS}
            label={t.virtual_sort()}
            align={MenuAlign.LEFT}
            onchange={(next) => showTab(VIRTUAL_SORT_PARAM, next)}
          />
        </span>
      </div>
    {/if}
    <VirtualList
      items={entries}
      key={({ strategy }) => strategy.id}
      estimate={STRATEGY_ROW_ESTIMATE_PX}
      size={ListSize.WHOLE}
      tag="ul"
      class="m-0 list-none rounded-lg border p-0"
      data-virtual-board
    >
      {#snippet item(entry, index)}{@render row(entry, index)}{/snippet}
    </VirtualList>
  </Panel>
{/if}

<VirtualRestart
  accountId={account.id}
  target={restarting}
  onclose={(done) => {
    restarted = done ? (restarting?.strategy.id ?? null) : null;
    restarting = null;
  }}
/>
