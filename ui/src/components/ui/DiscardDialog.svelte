<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Dialog from "./Dialog.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! Asks before what is not saved is lost, a dialog closed or a page left.
  type DiscardDialogPropsType = { open: boolean; onkeep: () => void; ondiscard: () => void };

  let { open, onkeep, ondiscard }: DiscardDialogPropsType = $props();
</script>

<Dialog
  {open}
  title={t.discard_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={onkeep}
>
  <p class="text-hint text-muted-foreground">{t.common_unsaved_lost()}</p>
  {#snippet footer()}
    <TextButton
      label={t.discard_keep()}
      icon={IconName.EDIT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onkeep}
    />
    <TextButton
      label={t.discard_confirm()}
      icon={IconName.TRASH}
      variant={ButtonVariant.DANGER}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={ondiscard}
    />
  {/snippet}
</Dialog>
