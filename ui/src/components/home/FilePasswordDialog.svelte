<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import ActionButton from "../ui/ActionButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import FormField from "../ui/FormField.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! A wrong password leaves the window open and the file chosen: only another one is asked.
  type FilePasswordDialogPropsType = {
    open: boolean;
    busy: boolean;
    wrong: boolean;
    onsubmit: (password: string) => void;
    onclose: () => void;
  };

  let { open, busy, wrong, onsubmit, onclose }: FilePasswordDialogPropsType = $props();

  let password = $state("");

  $effect.pre(() => {
    if (!open) {
      password = "";
    }
  });

  const submit = (): void => {
    if (password !== "" && !busy) {
      onsubmit(password);
    }
  };
</script>

<Dialog
  {open}
  title={t.accounts_file_protected_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  {busy}
  closeLabel={t.common_close()}
  {onclose}
>
  <p class="text-hint text-muted-foreground">{t.accounts_file_protected_text()}</p>
  <form
    onsubmit={(event) => {
      event.preventDefault();
      submit();
    }}
  >
    <FormField
      id="accounts-file-open-password"
      label={t.accounts_file_password()}
      error={wrong ? t.accounts_file_wrong_password() : undefined}
    >
      <SecretInput
        id="accounts-file-open-password"
        aria-invalid={wrong}
        bind:value={password}
        autocomplete="off"
      />
    </FormField>
  </form>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={busy}
      onclick={onclose}
    />
    <ActionButton
      icon={IconName.UNLOCK}
      label={t.home_open()}
      busyLabel={t.common_opening()}
      {busy}
      disabled={password === ""}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={submit}
    />
  {/snippet}
</Dialog>
