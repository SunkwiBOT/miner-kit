<script lang="ts">
  import { untrack } from "svelte";

  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import CheckList, { type CheckItemType } from "../../ui/CheckList.svelte";
  import Dialog from "../../ui/Dialog.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";

  // ! Several channels of the account's list ticked at once, saved together. `items` name each one
  // by its login, `chosen` those ticked as the window opens.
  type ChannelsDialogPropsType = {
    open: boolean;
    title: string;
    text: string;
    items: CheckItemType[];
    chosen: string[];
    onsave: (logins: string[]) => void;
    onclose: () => void;
  };

  let { open, title, text, items, chosen, onsave, onclose }: ChannelsDialogPropsType = $props();

  let ticked = $state<string[]>([]);
  let opened = $state<string[]>([]);

  $effect(() => {
    if (open) {
      untrack(() => {
        ticked = [...chosen];
        opened = [...chosen];
      });
    }
  });

  const dirty = $derived(
    ticked.length !== opened.length || ticked.some((login) => !opened.includes(login)),
  );
</script>

<Dialog
  {open}
  {title}
  wide={false}
  dismissible={true}
  {dirty}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-3" data-channels-dialog>
    <p class="text-hint text-muted-foreground"><RichText {text} /></p>
    <CheckList
      {items}
      selected={ticked}
      label={title}
      allLabel={t.common_select_all()}
      noneLabel={t.common_select_none()}
      search={t.channel_points_search()}
      empty={t.account_points_empty()}
      onchange={(logins) => (ticked = logins)}
    />
  </div>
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
        onsave(ticked);
        onclose();
      }}
    />
  {/snippet}
</Dialog>
