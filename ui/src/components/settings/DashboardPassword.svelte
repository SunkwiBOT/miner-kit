<script lang="ts">
  import { changePassword } from "../../lib/api/client";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { describeError, toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { reportFailure } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import PasswordForm from "./PasswordForm.svelte";
  import type { PasswordSavedType } from "./settings.types";

  // ! The password chosen at the first visit, changed here: one set on the server is changed there.
  let changing = $state(false);

  const save = async (next: string, current: string): Promise<PasswordSavedType> => {
    try {
      await changePassword(current, next);
      changing = false;
      toast(ToastKind.SUCCESS, t.common_saved());

      return { done: true };
    } catch (e: unknown) {
      const { code } = toApiError(e);

      if (code === ErrorApiMessage.WRONG_PASSWORD) {
        return { done: false, currentError: t.auth_wrong() };
      }

      if (code === ErrorApiMessage.PASSWORD_TOO_WEAK) {
        return { done: false, nextError: describeError(e) };
      }

      reportFailure(e);

      return { done: false };
    }
  };
</script>

{#if changing}
  <PasswordForm
    asksCurrent={true}
    minLength={app.auth.password.min_chars}
    rules={t.settings_dashboard_password_rules({ minLength: strong(app.auth.password.min_chars) })}
    label={t.security_change()}
    busyLabel={t.security_changing()}
    onsave={save}
    oncancel={() => (changing = false)}
  />
{:else}
  <div class="flex">
    <TextButton
      label={t.security_change()}
      icon={IconName.EDIT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => (changing = true)}
    />
  </div>
{/if}
