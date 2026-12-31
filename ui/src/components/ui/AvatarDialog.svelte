<script lang="ts">
  import { untrack } from "svelte";

  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import { chosenAvatar, newAvatarSeed } from "../../lib/accounts/chosen-avatar";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChosenAvatarType } from "../../lib/bindings/ChosenAvatarType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { run } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { accountPerson, personMarker } from "../../lib/text.utils";
  import ActionButton from "./ActionButton.svelte";
  import Avatar from "./Avatar.svelte";
  import Dialog from "./Dialog.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { AvatarSize } from "./picture.constants";

  type AvatarDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    onclose: () => void;
  };

  let { open, account, onclose }: AvatarDialogPropsType = $props();

  let drawn = $state.raw<ChosenAvatarType>();
  let saving = $state(false);

  const shown = $derived({ ...account, chosen_avatar: drawn ?? account.chosen_avatar });

  $effect.pre(() => {
    if (open) {
      untrack(() => (drawn = undefined));
    }
  });

  const save = async (chosen: ChosenAvatarType | undefined): Promise<void> => {
    saving = true;

    const done = await run({
      command: CommandName.SET_ACCOUNT_AVATAR,
      account_id: account.id,
      seed: chosen?.seed ?? null,
    });

    saving = false;

    if (!done) {
      return;
    }

    onclose();
    toast(ToastKind.SUCCESS, chosen ? t.avatar_saved() : t.avatar_removed(), {
      description: chosen
        ? t.avatar_saved_detail({ account: personMarker(0) })
        : t.avatar_removed_detail({ account: personMarker(0) }),
      people: [accountPerson({ ...account, chosen_avatar: chosen })],
    });
  };
</script>

<Dialog
  {open}
  title={t.avatar_title()}
  wide={false}
  dismissible={true}
  dirty={drawn !== undefined}
  busy={saving}
  closeLabel={t.common_close()}
  {onclose}
>
  <p class="text-hint text-muted-foreground">
    <RichText
      text={t.avatar_text({ account: personMarker(0) })}
      people={[accountPerson(account)]}
    />
  </p>
  <div class="flex flex-col items-center gap-3 py-2" data-avatar-preview>
    <Avatar url={accountPicture(shown)} name={accountName(account)} size={AvatarSize.XL} />
    <TextButton
      label={t.avatar_shuffle()}
      icon={IconName.SHUFFLE}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving}
      onclick={() => (drawn = chosenAvatar(newAvatarSeed()))}
    />
  </div>
  <p class="text-hint text-muted-foreground"><RichText text={t.avatar_both()} /></p>
  {#snippet footer()}
    {#if account.chosen_avatar}
      <span class="sm:mr-auto">
        <TextButton
          label={t.avatar_reset()}
          icon={IconName.UNDO}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={saving}
          onclick={() => save(undefined)}
        />
      </span>
    {/if}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving}
      onclick={onclose}
    />
    <ActionButton
      icon={IconName.CHECK}
      label={t.common_save()}
      busyLabel={t.common_saving()}
      busy={saving}
      disabled={drawn === undefined}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={() => save(drawn)}
    />
  {/snippet}
</Dialog>
