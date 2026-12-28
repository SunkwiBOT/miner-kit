<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Command, CommandItem, CommandList } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { excludeChannel } from "../../lib/accounts/excluded-channels";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import type { SlotViewType } from "../../lib/bindings/SlotViewType";
  import { rememberChannels } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { coreLimits } from "../../lib/state/limits";
  import { run } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { personMarker, strong } from "../../lib/text.utils";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonVariant,
  } from "../ui/button.constants";
  import {
    MENU_DESCRIBED_WIDTH_CLASSES,
    MENU_EDGE_GAP,
    MENU_ITEM_CLASSES,
  } from "../ui/menu.constants";

  // ! A watched channel, left for a while or for good. `slot`: the place that watches it.
  type ChannelChoicePropsType = { account: AccountSnapshotType; slot: SlotViewType };

  let { account, slot }: ChannelChoicePropsType = $props();

  let open = $state(false);
  let busy = $state(false);

  const channel = $derived(slot.channel);
  const minutes = $derived(strong(coreLimits().channel_break_minutes));

  // ! What takes the place is not known here, a Drop or points, nor why nothing can: live channels
  // may be banned, left for a while or left out too.
  const change = $derived(
    slot.replaceable ? t.channel_change_other({ minutes }) : t.channel_change_none(),
  );

  const leave = async (): Promise<void> => {
    const { id, display_name, avatar_url, login } = channel;

    open = false;
    busy = true;

    if (
      await run({ command: CommandName.CHANGE_CHANNEL, account_id: account.id, channel_id: id })
    ) {
      toast(ToastKind.SUCCESS, t.channel_changed(), {
        description: t.channel_changed_detail({ channel: personMarker(0), minutes }),
        people: [{ name: display_name, avatar: avatar_url, channel: login }],
      });
    }

    busy = false;
  };

  const exclude = (): void => {
    open = false;
    rememberChannels([channel]);
    void excludeChannel(account, channel, true);
  };
</script>

<Popover bind:open>
  <PopoverTrigger>
    {#snippet child({ props })}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
        size={BUTTON_SIZES[ButtonSize.SM]}
        class={BUTTON_VARIANT_CLASSES[ButtonVariant.OUTLINE]}
        type="button"
        aria-label={t.channel_change_named({ channel: channel.display_name })}
        aria-busy={busy}
        disabled={busy}
        data-channel-choice
      >
        {t.channel_change()}
        {#if busy}
          <Spinner size={BUTTON_ICON_SIZES[ButtonSize.SM]} />
        {:else}
          <Icon name={IconName.DOWN} size={BUTTON_ICON_SIZES[ButtonSize.SM]} class="opacity-70" />
        {/if}
      </Button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent class={MENU_DESCRIBED_WIDTH_CLASSES} align="end" collisionPadding={MENU_EDGE_GAP}>
    <Command label={t.channel_change()}>
      <CommandList class="p-1" aria-label={t.channel_change()}>
        <CommandItem
          value="change"
          class={MENU_ITEM_CLASSES}
          disabled={!slot.replaceable}
          onSelect={() => void leave()}
        >
          <Icon name={IconName.REFRESH} size={16} />
          <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span>{t.channel_change_item()}</span>
            <span class="text-xs leading-snug font-normal text-muted-foreground">
              <RichText text={change} />
            </span>
          </span>
        </CommandItem>
        <CommandItem value="never" class={MENU_ITEM_CLASSES} onSelect={exclude}>
          <Icon name={IconName.OCTAGON_X} size={16} />
          <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span>{t.channel_never()}</span>
            <span class="text-xs leading-snug font-normal text-muted-foreground">
              <RichText text={t.channel_never_hint()} />
            </span>
          </span>
        </CommandItem>
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>
