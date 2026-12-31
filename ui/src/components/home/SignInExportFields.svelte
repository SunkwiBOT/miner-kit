<script lang="ts">
  import { slide } from "svelte/transition";

  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { FIELD_GRID_CLASSES } from "../settings/settings.constants";
  import FormField from "../ui/FormField.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import { SECTION_SLIDE_MS } from "./home.constants";

  // ! What an export with the accounts' sign-in asks: the password that opens this app, when there
  // is one, then the file's own, which may stay empty.
  type SignInExportFieldsPropsType = {
    asksOwn: boolean;
    minLength: number;
    own: string;
    ownError: string | undefined;
    password: string;
    confirm: string;
    mismatch: boolean;
  };

  let {
    asksOwn,
    minLength,
    own = $bindable(),
    ownError,
    password = $bindable(),
    confirm = $bindable(),
    mismatch,
  }: SignInExportFieldsPropsType = $props();
</script>

<div class="@container" transition:slide={{ duration: SECTION_SLIDE_MS }} data-sign-in-export>
  <div class="flex flex-col gap-4 pt-1">
    <div class="flex flex-col gap-1.5">
      <div class={FIELD_GRID_CLASSES}>
        <FormField id="accounts-file-password" label={t.accounts_file_password()}>
          <SecretInput
            id="accounts-file-password"
            bind:value={password}
            autocomplete="new-password"
          />
        </FormField>
        <FormField
          id="accounts-file-confirm"
          label={t.security_confirm()}
          error={mismatch ? t.settings_vault_mismatch() : undefined}
        >
          <SecretInput
            id="accounts-file-confirm"
            aria-invalid={mismatch}
            bind:value={confirm}
            autocomplete="new-password"
          />
        </FormField>
      </div>
      <span class="text-hint text-muted-foreground">
        <RichText text={t.accounts_file_password_rules({ minLength: strong(minLength) })} />
      </span>
    </div>
    {#if password === ""}
      <div transition:slide={{ duration: SECTION_SLIDE_MS }} data-clear-file-warning>
        <Notice tone={NoticeTone.DANGER} text={t.accounts_file_warning()} />
      </div>
    {/if}
    {#if asksOwn}
      <FormField
        id="accounts-file-own"
        label={t.accounts_file_current()}
        hint={t.accounts_file_current_hint()}
        error={ownError}
      >
        <SecretInput
          id="accounts-file-own"
          aria-invalid={ownError !== undefined}
          bind:value={own}
          autocomplete="current-password"
        />
      </FormField>
    {/if}
  </div>
</div>
