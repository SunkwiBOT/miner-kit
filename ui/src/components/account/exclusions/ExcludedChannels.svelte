<script lang="ts">
  import { cn } from "$lib/utils";
  import { excludeChannel, excludedPerson } from "../../../lib/accounts/excluded-channels";
  import { sidesText } from "../../../lib/accounts/exclusion-edits";
  import { EXCLUSION_MODULES, EXCLUSION_SIDES } from "../../../lib/accounts/exclusions.utils";
  import { streamerView } from "../../../lib/accounts/streamer-view.utils";
  import { ownedByAny } from "../../../lib/accounts/own-channel";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ExcludedChannelType } from "../../../lib/bindings/ExcludedChannelType";
  import { ExclusionList } from "../../../lib/bindings/ExclusionList";
  import type { SearchChannelType } from "../../../lib/bindings/SearchChannelType";
  import type { SearchResponseType } from "../../../lib/bindings/SearchResponseType";
  import {
    ensureChannels,
    rememberChannels,
    searchedChannel,
  } from "../../../lib/channels/channels.svelte";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { matchesSearch, normalizeSearch } from "../../../lib/search/search.utils";
  import { accountPerson, personMarker } from "../../../lib/text.utils";
  import { channelUrl } from "../../../platform/links";
  import { channelVerified } from "../../../platform/search";
  import AddPicker from "../../ui/AddPicker.svelte";
  import Badge from "../../ui/Badge.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import LinkPair from "../../ui/LinkPair.svelte";
  import LinkTwin from "../../ui/LinkTwin.svelte";
  import Panel, { type PanelFoldType } from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import SearchNoResult from "../../ui/SearchNoResult.svelte";
  import TextLink from "../../ui/TextLink.svelte";
  import VerifiedBadge from "../../ui/VerifiedBadge.svelte";
  import VirtualList from "../../ui/VirtualList.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import { SEARCH_FROM } from "../../ui/menu.constants";
  import { AvatarSize } from "../../ui/picture.constants";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "../../ui/ui.constants";

  // ! The channels never watched, on every side: no switch, an entry is there or is not.
  type ExcludedChannelsPropsType = {
    account: AccountSnapshotType;
    fold: PanelFoldType | undefined;
  };

  let { account, fold }: ExcludedChannelsPropsType = $props();

  const EXCLUDED_ROW_ESTIMATE_PX = 68;

  const channels = $derived(account.settings.exclusions.channels);
  const listed = $derived(
    new Set(
      account.settings.channel_points.streamers.map(
        ({ login }) => streamerView(account, login)?.channel?.id ?? login,
      ),
    ),
  );

  let removing = $state<ExcludedChannelType | null>(null);
  let query = $state("");

  const found = $derived.by(() => {
    const needle = normalizeSearch(channels.length >= SEARCH_FROM ? query : "");

    return channels.filter((channel) =>
      [channel.login, excludedPerson(channel).name].some((name) => matchesSearch(name, needle)),
    );
  });

  $effect(() => ensureChannels(channels.map(({ login }) => login)));

  // ! An account's own channel is never watched already.
  const offers = (_query: string, found: SearchResponseType): SearchChannelType[] =>
    found.channels.filter((channel) => !ownedByAny([account], channel.id));

  const add = (found: SearchChannelType): void => {
    rememberChannels([searchedChannel(found)]);
    void excludeChannel(account, found, true);
  };
</script>

{#snippet lead(found: SearchChannelType)}
  <ChannelAvatar
    url={found.avatar_url}
    name={found.display_name}
    size={AvatarSize.MD}
    live={found.live}
  />
{/snippet}

{#snippet badges(found: SearchChannelType)}
  {#if channelVerified(found)}<VerifiedBadge />{/if}
{/snippet}

{#snippet row(channel: ExcludedChannelType)}
  {@const { name, avatar } = excludedPerson(channel)}
  {@const target = { url: channelUrl(channel.login) }}
  <li
    class={cn(
      ROW_SURFACE_CLASSES,
      ROW_HOVER_CLASSES,
      "flex shrink-0 items-center gap-3 border-b px-3 py-2.5 last:border-b-0",
    )}
    data-excluded-channel={channel.login}
  >
    <LinkPair>
      <LinkTwin {target} live={false}>
        <ChannelAvatar url={avatar} {name} size={AvatarSize.LG} live={false} />
      </LinkTwin>
      <span class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
        <span class="flex min-w-0 flex-1 basis-40 flex-col items-start gap-0.5">
          <TextLink text={name} target={{ ...target, mark: LinkMark.END }} size={LinkSize.MD} />
          <span class="text-hint text-muted-foreground">
            <RichText text={t.exclusions_channel_text({ sides: sidesText(EXCLUSION_SIDES) })} />
          </span>
        </span>
        {#if listed.has(channel.id) || listed.has(channel.login)}
          <Badge
            text={t.exclusions_channel_listed()}
            meaning={BadgeMeaning.ATTENTION}
            icon={IconName.STAR}
            hint={t.exclusions_channel_listed_hint()}
          />
        {/if}
      </span>
    </LinkPair>
    <IconButton
      icon={IconName.TRASH}
      label={t.exclusions_remove_label({ name })}
      busy={false}
      disabled={false}
      variant={ButtonVariant.DANGER_GHOST}
      size={ButtonSize.SM}
      onclick={() => (removing = channel)}
    />
  </li>
{/snippet}

<Panel
  {fold}
  title={t.exclusions_channels()}
  count={channels.length}
  description={t.exclusions_channels_hint()}
>
  {#snippet actions()}
    <AddPicker
      label={t.channel_points_add_title()}
      placeholder={t.account_points_add_placeholder()}
      description={t.exclusions_add_channel_text({ account: personMarker(0) })}
      people={[accountPerson(account)]}
      remote={true}
      {offers}
      key={(found) => found.id}
      name={(found) => found.display_name}
      taken={(found) => channels.some(({ id }) => id === found.id)}
      details={() => []}
      {lead}
      {badges}
      onpick={add}
    />
  {/snippet}
  <div data-module={EXCLUSION_MODULES[ExclusionList.CHANNEL]}>
    {#if channels.length === 0}
      <EmptyState text={t.exclusions_channels_empty()} />
    {:else}
      {#if channels.length >= SEARCH_FROM}
        <div class="max-w-72 pb-3">
          <SearchField
            bind:value={query}
            busy={false}
            placeholder={t.channel_points_search()}
            aria-label={t.channel_points_search()}
          />
        </div>
        <SearchNoResult shown={found.length === 0} {query} />
      {/if}
      <VirtualList
        items={found}
        key={(channel) => channel.id}
        estimate={EXCLUDED_ROW_ESTIMATE_PX}
        tag="ul"
        class="m-0 list-none rounded-lg border p-0"
        data-exclusions-list
      >
        {#snippet item(channel)}{@render row(channel)}{/snippet}
      </VirtualList>
    {/if}
  </div>
</Panel>

<ConfirmDialog
  open={removing !== null}
  title={t.exclusions_remove_title_channel()}
  text={t.exclusions_remove_channel({
    channel: personMarker(0),
    sides: sidesText(EXCLUSION_SIDES),
  })}
  people={removing ? [excludedPerson(removing)] : []}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    if (removing) {
      void excludeChannel(account, removing, false);
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>
