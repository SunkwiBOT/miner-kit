<script lang="ts">
  import { CommandName } from "../../lib/bindings/CommandName";
  import { sendCommand, signIn } from "../../lib/api/client";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { PasswordOrigin } from "../../lib/bindings/PasswordOrigin";
  import { describeError, toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { app } from "../../lib/state/app.svelte";
  import { checkSession, enterDashboard, refresh, sessionEnded } from "../../lib/state/session";
  import { toast } from "../../lib/state/toasts";
  import { code } from "../../lib/text.utils";
  import { PASSWORD_ENV } from "../settings/settings.constants";
  import ActionButton from "../ui/ActionButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import GateScreen from "./GateScreen.svelte";
  import { LockKind } from "./layout.constants";

  type LockScreenPropsType = { kind: LockKind };

  let { kind }: LockScreenPropsType = $props();

  let password = $state("");
  let wrong = $state(false);
  let busy = $state(false);

  const dashboard = $derived(kind === LockKind.DASHBOARD);

  const wrongText = $derived.by(() => {
    if (!dashboard) {
      return t.unlock_wrong();
    }

    return app.auth.password.origin === PasswordOrigin.GIVEN_OVER_CHOSEN
      ? t.auth_wrong_over_chosen({ passwordVariable: code(PASSWORD_ENV) })
      : t.auth_wrong();
  });

  const signInDashboard = async (): Promise<void> => {
    await signIn(password);
    await enterDashboard();
  };

  const unlockVault = async (): Promise<void> => {
    await sendCommand({ command: CommandName.UNLOCK, passphrase: password });
    await refresh();
  };

  const submit = async (event: SubmitEvent): Promise<void> => {
    event.preventDefault();
    busy = true;
    wrong = false;

    try {
      await (dashboard ? signInDashboard() : unlockVault());
      password = "";
    } catch (e: unknown) {
      const error = toApiError(e);
      const wrongCode = dashboard
        ? ErrorApiMessage.WRONG_PASSWORD
        : ErrorApiMessage.WRONG_PASSPHRASE;

      if (error.code === wrongCode) {
        wrong = true;
      } else if (error.code === ErrorApiMessage.UNAUTHORIZED) {
        sessionEnded();
      } else if (error.code === ErrorApiMessage.PASSWORD_NOT_CHOSEN) {
        await checkSession();
      } else {
        toast(ToastKind.ERROR, t.action_failed(), { description: describeError(error) });
      }
    } finally {
      busy = false;
    }
  };
</script>

<GateScreen
  title={dashboard ? t.auth_title() : t.unlock_title()}
  text={dashboard ? t.auth_text() : t.unlock_text()}
>
  <form class="flex flex-col gap-4 text-left" onsubmit={submit}>
    <FormField
      id="lock-password"
      label={dashboard ? t.auth_password() : t.unlock_passphrase()}
      error={wrong ? wrongText : undefined}
    >
      <SecretInput
        id="lock-password"
        bind:value={password}
        autocomplete="current-password"
        aria-invalid={wrong}
      />
    </FormField>
    <ActionButton
      icon={IconName.UNLOCK}
      label={dashboard ? t.auth_button() : t.unlock_button()}
      busyLabel={dashboard ? t.auth_signing_in() : t.unlock_unlocking()}
      {busy}
      disabled={!password}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.SUBMIT}
      class="w-full"
    />
  </form>
</GateScreen>
