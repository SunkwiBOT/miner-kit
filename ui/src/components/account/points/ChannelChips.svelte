<script lang="ts">
  import type { Snippet } from "svelte";

  import { Button } from "$lib/components/ui/button";

  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import ChipRemoveButton from "../../ui/ChipRemoveButton.svelte";
  import { BUTTON_VARIANTS, ButtonVariant } from "../../ui/button.constants";
  import { NAMES_SHOWN } from "../../ui/name-list.constants";
  import { AvatarSize } from "../../ui/picture.constants";

  // ! The first channels of a list, each with a × that takes it out, then how many more there are,
  // which `onmore` shows in full; `children` the button that adds some.
  type ChannelChipsPropsType = {
    logins: string[];
    channelOf: (login: string) => ChannelType | undefined;
    // ! What a channel must say beside its name (its bets stopped, for instance).
    beside?: Snippet<[string]>;
    children: Snippet;
    onremove: (login: string) => void;
    onmore: () => void;
    // ! What the list holds, for who hears the count.
    title: string;
  };

  let { logins, channelOf, beside, children, onremove, onmore, title }: ChannelChipsPropsType =
    $props();

  const hidden = $derived(Math.max(0, logins.length - NAMES_SHOWN));
</script>

<div class="flex flex-wrap items-center gap-2" data-channel-chips>
  {#each logins.slice(0, NAMES_SHOWN) as login (login)}
    {@const channel = channelOf(login)}
    {@const name = channel?.display_name ?? login}
    <span
      class="inline-flex min-h-8 max-w-full items-center gap-2 rounded-md border pr-1.5 pl-2 text-sm font-semibold"
      data-channel-chip={login}
    >
      <ChannelAvatar url={channel?.avatar_url} {name} size={AvatarSize.XS} live={false} />
      <span class="min-w-0 truncate">{name}</span>
      {@render beside?.(login)}
      <ChipRemoveButton {name} iconSize={14} onclick={() => onremove(login)} />
    </span>
  {/each}
  {#if hidden > 0}
    <Button
      variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
      size="sm"
      class="tabular-nums"
      data-channel-chips-more
      onclick={onmore}
    >
      +{number(hidden)}<span class="sr-only">
        {t.name_list_show_all({ listTitle: title, nameCount: number(logins.length) })}
      </span>
    </Button>
  {/if}
  {@render children()}
</div>
