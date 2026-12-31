<script lang="ts">
  import { TableCell, TableRow } from "$lib/components/ui/table";
  import { cn } from "$lib/utils";
  import { INLINE_PICTURE_GAP_CLASSES } from "./ui/ui.constants";
  import type { JournalPredictionType } from "../lib/bindings/JournalPredictionType";
  import type { MinerEventType } from "../lib/bindings/MinerEventType";
  import { BadgeMeaning } from "../lib/badge-meanings.constants";
  import { IconName } from "../lib/icons.constants";
  import { journalView } from "../lib/journal/journal-view.utils";
  import { accountPicture } from "../lib/accounts/account-name";
  import { eventNamesAccount } from "../lib/events/event-text.utils";
  import { EVENT_ICONS, EVENT_MEANINGS } from "../lib/events/events.constants";
  import { eventIcon } from "../lib/events/events.utils";
  import { EVENT_KIND_LABELS } from "../lib/events/labels.utils";
  import CategoryName from "./ui/CategoryName.svelte";
  import ChannelLink from "./ui/ChannelLink.svelte";
  import { app } from "../lib/state/app.svelte";
  import { t } from "../lib/i18n/i18n.svelte";
  import { nameText, personMarker, type TextPersonType } from "../lib/text.utils";
  import type { RepeatType } from "../lib/journal/journal.utils";
  import EntryTime from "./journal/EntryTime.svelte";
  import RepeatBadge from "./journal/RepeatBadge.svelte";
  import Avatar from "./ui/Avatar.svelte";
  import Badge from "./ui/Badge.svelte";
  import EmptyValue from "./ui/EmptyValue.svelte";
  import MiningBadge from "./ui/MiningBadge.svelte";
  import Part from "./ui/Part.svelte";
  import Parts from "./ui/Parts.svelte";
  import RichText from "./ui/RichText.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import Tip from "./ui/Tip.svelte";
  import { AvatarSize, PictureKind, ThumbSize } from "./ui/picture.constants";

  type HistoryEventPropsType = {
    event: MinerEventType;
    prediction?: JournalPredictionType;
    at: string;
    repeat: RepeatType | undefined;
    showAccount: boolean;
    wide: boolean;
  };

  let { event, prediction, at, repeat, showAccount, wide }: HistoryEventPropsType = $props();

  const { owner, login, accountName, miner, sentence, detail, game } = $derived(
    journalView(event, prediction, app.snapshot?.accounts ?? []),
  );

  // ! A card names who and where in one phrase (« account at channel »): each language orders the two.
  const where = $derived.by((): { text: string; people: TextPersonType[] } | null => {
    const account: TextPersonType | null =
      showAccount && event.account_id && !eventNamesAccount(event)
        ? { name: accountName, avatar: owner && accountPicture(owner), channel: null }
        : null;
    const channel: TextPersonType | null = login
      ? { name: event.context.channel_name ?? login, avatar: event.context.avatar, channel: login }
      : null;

    if (account && channel) {
      return {
        text: t.journal_account_at_channel({ account: personMarker(0), channel: personMarker(1) }),
        people: [account, channel],
      };
    }

    const alone = account ?? channel;

    return alone ? { text: personMarker(0), people: [alone] } : null;
  });
</script>

{#snippet eventPicture()}
  <span class="flex shrink-0" data-event-picture>
    <Thumb
      src={undefined}
      kind={PictureKind.TILE}
      size={ThumbSize.SM}
      fallback={{ icon: eventIcon(event) }}
    />
  </span>
{/snippet}

{#snippet gameName(size: ThumbSize)}
  {#if game}<CategoryName name={game.name} url={game.url} art={game.art} {size} />{/if}
{/snippet}

{#snippet sentenceText()}
  <span class="leading-snug break-words">
    <RichText {...sentence} />
  </span>
{/snippet}

{#snippet channelLink(channel: string, size: AvatarSize)}
  {@const channelName = event.context.channel_name ?? channel}
  <ChannelLink login={channel} name={channelName} avatar={event.context.avatar} {size} />
{/snippet}

<!-- ! A prediction only recorded never reads as one the account had its own hand in. -->
{#snippet kindBadge()}
  {#if prediction}
    <Badge
      text={t.journal_recorded()}
      meaning={BadgeMeaning.LABEL}
      icon={IconName.EYE}
      hint={t.journal_recorded_hint()}
    />
  {:else}
    <Badge
      text={EVENT_KIND_LABELS[event.kind]()}
      meaning={EVENT_MEANINGS[event.kind]}
      icon={EVENT_ICONS[event.kind]}
    />
  {/if}
{/snippet}

{#snippet minerBadge()}
  {#if miner}<MiningBadge of={{ ...event.context, miner }} />{/if}
{/snippet}

{#if wide}
  <TableRow data-prediction={prediction?.id}>
    <!-- ! The date over its time: the narrowest column the table can keep. -->
    <TableCell class="pl-0 text-xs text-muted-foreground tabular-nums">
      <EntryTime {at} {repeat} seconds={false} stacked={true} />
    </TableCell>
    {#if showAccount}
      <TableCell>
        {#if event.account_id}
          <Tip text={nameText(accountName)} whenCut={true}>
            {#snippet children(props)}
              <span
                {...props}
                tabindex="-1"
                class={cn(
                  "inline-flex min-w-max items-center whitespace-nowrap",
                  INLINE_PICTURE_GAP_CLASSES,
                )}
              >
                <Avatar
                  url={owner && accountPicture(owner)}
                  name={accountName}
                  size={AvatarSize.XS}
                />
                <span class="truncate font-semibold">{accountName}</span>
              </span>
            {/snippet}
          </Tip>
        {:else}
          <EmptyValue />
        {/if}
      </TableCell>
    {/if}
    <TableCell class="max-w-0 whitespace-normal">
      <span class="flex items-center gap-2.5">
        {@render eventPicture()}
        <Tip {...sentence} whenCut={true}>
          {#snippet children(props)}
            <span {...props} tabindex="-1" class="flex min-w-0 flex-col">
              <!-- ! A pictured name never splits: it takes a line of its own when the one before is full. -->
              <span class="line-clamp-3">{@render sentenceText()}</span>
              {#if detail.length > 0}<Parts class="text-xs text-muted-foreground">
                  {#each detail as part, index (index)}<Part>
                      <!-- ! A prediction is told whole: its sides and the reason have no other place. -->
                      <span class={prediction ? "break-words" : "truncate"}>
                        <RichText {...part} />
                      </span>
                    </Part>{/each}
                </Parts>{/if}
            </span>
          {/snippet}
        </Tip>
      </span>
    </TableCell>
    <TableCell>
      {#if login}
        <Tip text={nameText(event.context.channel_name ?? login)} whenCut={true}>
          {#snippet children(props)}
            <span {...props} tabindex="-1" class="inline-flex min-w-max whitespace-nowrap">
              {@render channelLink(login, AvatarSize.MD)}
            </span>
          {/snippet}
        </Tip>
      {:else}
        <EmptyValue />
      {/if}
    </TableCell>
    <TableCell>
      {#if game}<Tip text={nameText(game.name)} whenCut={true}>
          {#snippet children(props)}
            <span
              {...props}
              tabindex="-1"
              class="inline-flex min-w-max whitespace-nowrap"
              data-event-game
            >
              {@render gameName(ThumbSize.SM)}
            </span>
          {/snippet}
        </Tip>{:else}<EmptyValue />{/if}
    </TableCell>
    <TableCell>
      <span class="inline-flex items-center gap-1.5">
        {@render kindBadge()}{#if repeat}<RepeatBadge {at} {repeat} />{/if}
      </span>
    </TableCell>
    <TableCell>
      {#if miner}{@render minerBadge()}{:else}<EmptyValue />{/if}
    </TableCell>
  </TableRow>
{:else}
  <li class="flex gap-2.5 py-3" data-prediction={prediction?.id}>
    {@render eventPicture()}
    <div class="flex min-w-0 flex-1 flex-col gap-1">
      {@render sentenceText()}
      {#if detail.length > 0}<Parts class="text-xs break-words text-muted-foreground">
          {#each detail as part, index (index)}<Part><RichText {...part} /></Part>{/each}
        </Parts>{/if}
      <!-- ! « date · account at channel · game », wrapping between words. -->
      <Parts class="text-xs leading-relaxed text-muted-foreground">
        <Part class="tabular-nums">
          <EntryTime {at} {repeat} seconds={false} stacked={false} />
        </Part>{#if where}<Part>
            <span data-event-where>
              <RichText text={where.text} people={where.people} />
            </span>
          </Part>{/if}{#if game}<Part>
            <span data-event-game>
              {@render gameName(ThumbSize.XS)}
            </span>
          </Part>{/if}
      </Parts>
      <span class="flex flex-wrap items-center gap-1.5">
        {@render kindBadge()}
        {#if repeat}<RepeatBadge {at} {repeat} />{/if}
        {@render minerBadge()}
      </span>
    </div>
  </li>
{/if}
