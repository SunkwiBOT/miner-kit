<script lang="ts">
  import { choosePassword } from "../../lib/api/client";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { describeError, toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { SITE } from "../../lib/partners.constants";
  import { passwordLength } from "../../lib/passwords.utils";
  import { app } from "../../lib/state/app.svelte";
  import { enterDashboard, openDashboard } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { code, strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import GateScreen from "./GateScreen.svelte";

  let password = $state("");
  let again = $state("");
  let busy = $state(false);
  let taken = $state(false);
  let refused = $state<string>();

  const minLength = $derived(app.auth.password.min_chars);
  const fileName = $derived(code(app.auth.password.file));
  const length = $derived(passwordLength(password));
  const short = $derived(password.length > 0 && length < minLength);
  const mismatch = $derived(again.length > 0 && password !== again);
  const problem = $derived(
    short
      ? t.first_password_too_short({ count: strong(length), minLength: strong(minLength) })
      : refused,
  );

  const choose = async (event: SubmitEvent): Promise<void> => {
    event.preventDefault();
    busy = true;

    try {
      await choosePassword(password);
      await enterDashboard();
    } catch (e: unknown) {
      const { code: reason } = toApiError(e);

      if (reason === ErrorApiMessage.PASSWORD_ALREADY_CHOSEN) {
        taken = true;
      } else if (reason === ErrorApiMessage.PASSWORD_TOO_WEAK) {
        refused = describeError(e);
      } else {
        toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
      }
    } finally {
      busy = false;
    }
  };

  const signIn = async (): Promise<void> => {
    busy = true;
    await openDashboard();
    busy = false;
  };
</script>

{#if taken}
  <GateScreen title={t.first_password_taken_title()} text={t.first_password_taken_text()}>
    <div class="flex flex-col gap-4 text-left">
      <Notice tone={NoticeTone.WARNING} text={t.first_password_taken_notice()} />
      <Notice
        tone={NoticeTone.WARNING}
        text={t.first_password_taken_accounts({ fileName, siteName: SITE.product })}
      />
      <ActionButton
        icon={IconName.UNLOCK}
        label={t.auth_button()}
        busyLabel={t.auth_signing_in()}
        {busy}
        disabled={false}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        class="w-full"
        onclick={signIn}
      />
    </div>
  </GateScreen>
{:else}
  <GateScreen
    title={t.first_password_title()}
    text={app.auth.password.resets
      ? t.first_password_reset_text({ fileName })
      : t.first_password_text()}
  >
    <form class="flex flex-col gap-4 text-left" onsubmit={choose}>
      <Notice tone={NoticeTone.WARNING} text={t.first_password_notice()} />
      <FormField id="first-password" label={t.auth_password()} error={problem}>
        <SecretInput
          id="first-password"
          bind:value={password}
          autocomplete="new-password"
          aria-invalid={problem !== undefined}
          oninput={() => (refused = undefined)}
        />
      </FormField>
      <FormField
        id="first-password-again"
        label={t.first_password_again()}
        error={mismatch ? t.settings_vault_mismatch() : undefined}
      >
        <SecretInput
          id="first-password-again"
          bind:value={again}
          autocomplete="new-password"
          aria-invalid={mismatch}
        />
      </FormField>
      {#if problem === undefined && !mismatch}
        <span class="text-hint text-muted-foreground">
          <RichText text={t.first_password_rules({ minLength: strong(minLength) })} />
        </span>
      {/if}
      <ActionButton
        icon={IconName.LOCK}
        label={t.first_password_choose()}
        busyLabel={t.security_enabling()}
        {busy}
        disabled={length < minLength || password !== again}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.SUBMIT}
        class="w-full"
      />
    </form>
  </GateScreen>
{/if}
