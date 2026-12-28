<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { passwordLength } from "../../lib/passwords.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import RichText from "../ui/RichText.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { FIELD_GRID_CLASSES } from "./settings.constants";
  import type { PasswordSavedType } from "./settings.types";

  // ! A new password typed twice, after the present one when there is one: the app's own on the
  // desktop, the dashboard's on a server.
  type PasswordFormPropsType = {
    asksCurrent: boolean;
    minLength: number;
    rules: string;
    label: string;
    busyLabel: string;
    onsave: (next: string, current: string) => Promise<PasswordSavedType>;
    oncancel?: () => void;
  };

  let { asksCurrent, minLength, rules, label, busyLabel, onsave, oncancel }: PasswordFormPropsType =
    $props();

  let current = $state("");
  let next = $state("");
  let confirm = $state("");
  let busy = $state(false);
  let currentError = $state<string>();
  let nextError = $state<string>();

  const mismatch = $derived(confirm.length > 0 && next !== confirm);
  const canSave = $derived(
    passwordLength(next) >= minLength && next === confirm && (!asksCurrent || current.length > 0),
  );

  const save = async (event: SubmitEvent): Promise<void> => {
    event.preventDefault();

    if (!canSave || busy) {
      return;
    }

    busy = true;

    const saved = await onsave(next, current);

    busy = false;
    currentError = saved.currentError;
    nextError = saved.nextError;

    if (saved.done) {
      current = "";
      next = "";
      confirm = "";
    }
  };
</script>

<form class="flex flex-col gap-3" onsubmit={save}>
  {#if asksCurrent}
    <FormField id="pw-current" label={t.settings_vault_current()} error={currentError}>
      <SecretInput
        id="pw-current"
        aria-invalid={currentError !== undefined}
        bind:value={current}
        autocomplete="current-password"
      />
    </FormField>
  {/if}
  <div class={FIELD_GRID_CLASSES}>
    <FormField id="pw-new" label={t.security_new()} error={nextError}>
      <SecretInput
        id="pw-new"
        aria-invalid={nextError !== undefined}
        bind:value={next}
        autocomplete="new-password"
      />
    </FormField>
    <FormField
      id="pw-confirm"
      label={t.security_confirm()}
      error={mismatch ? t.settings_vault_mismatch() : undefined}
    >
      <SecretInput
        id="pw-confirm"
        aria-invalid={mismatch}
        bind:value={confirm}
        autocomplete="new-password"
      />
    </FormField>
  </div>
  {#if !mismatch}<span class="text-hint text-muted-foreground"><RichText text={rules} /></span>{/if}
  <div class="flex flex-wrap justify-end gap-2">
    {#if oncancel}
      <TextButton
        label={t.common_cancel()}
        icon={IconName.X}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={busy}
        onclick={oncancel}
      />
    {/if}
    <ActionButton
      icon={IconName.LOCK}
      {label}
      {busyLabel}
      {busy}
      disabled={!canSave}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.SUBMIT}
    />
  </div>
</form>
