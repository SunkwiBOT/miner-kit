<script lang="ts">
  import { tick } from "svelte";

  import { CommandName } from "../../lib/bindings/CommandName";
  import { isTauri } from "../../lib/api/tauri";
  import { AutoLock } from "../../lib/bindings/AutoLock";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { InstallKind } from "../../lib/bindings/InstallKind";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { PasswordOrigin } from "../../lib/bindings/PasswordOrigin";
  import { VaultMode } from "../../lib/bindings/VaultMode";
  import { minutes } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { HomeAssistantAppPage } from "../../lib/home-assistant/home-assistant.constants";
  import { AUTO_LOCK_MINUTES } from "../../lib/state/state.constants";
  import { app } from "../../lib/state/app.svelte";
  import { run } from "../../lib/state/session";
  import { revealCard } from "../../lib/state/section-spy.svelte";
  import { code, strong } from "../../lib/text.utils";
  import HomeAssistantPageButton from "../home-assistant/HomeAssistantPageButton.svelte";
  import { APP_TITLE } from "../../platform/platform.constants";
  import TextButton from "../ui/TextButton.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import FieldActions from "../ui/FieldActions.svelte";
  import FormField from "../ui/FormField.svelte";
  import Panel from "../ui/Panel.svelte";
  import RichText from "../ui/RichText.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import Select from "../ui/Select.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { coreLimits } from "../../lib/state/limits";
  import DashboardPassword from "./DashboardPassword.svelte";
  import PasswordForm from "./PasswordForm.svelte";
  import { PASSWORD_ENV, PUBLIC_URL_ENV } from "./settings.constants";
  import type { PasswordSavedType } from "./settings.types";

  type SettingsSecurityPropsType = { snapshot: SnapshotType; draft: GlobalSettingsType };

  let { snapshot, draft = $bindable() }: SettingsSecurityPropsType = $props();

  const hasPassword = $derived(snapshot.vault.mode === VaultMode.PASSPHRASE);
  const homeAssistant = $derived(snapshot.install_kind === InstallKind.HOME_ASSISTANT);

  const autoLocks = $derived(
    Object.values(AutoLock).map((value) => {
      const count = AUTO_LOCK_MINUTES[value];

      return { value, label: count === null ? t.settings_auto_lock_never() : minutes(count) };
    }),
  );

  let card = $state<HTMLElement>();

  $effect(() => {
    if (!app.revealPassword || !card) {
      return;
    }

    const target = card;

    app.revealPassword = false;
    void tick().then(() =>
      revealCard(target, target.querySelector<HTMLElement>("input") ?? target),
    );
  });

  const passwordOrigin = $derived.by(() => {
    const passwordVariable = code(PASSWORD_ENV);

    if (homeAssistant) {
      return t.settings_dashboard_password_home_assistant({
        appName: strong(APP_TITLE),
        passwordVariable,
      });
    }

    switch (app.auth.password.origin) {
      case PasswordOrigin.TO_CHOOSE:
      case PasswordOrigin.CHOSEN:
        return t.settings_dashboard_password_chosen({ fileName: code(app.auth.password.file) });
      case PasswordOrigin.GIVEN:
        return t.settings_dashboard_password_hint({ passwordVariable });
      case PasswordOrigin.GIVEN_OVER_CHOSEN:
        return `${t.settings_dashboard_password_hint({ passwordVariable })} ${t.settings_dashboard_password_over_chosen({ passwordVariable })}`;
    }
  });

  let editing = $state(false);
  let removal = $state("");
  let removingPassword = $state(false);
  let locking = $state(false);

  const setPassword = (current: string | null, next: string | null): Promise<boolean> =>
    run({ command: CommandName.SET_PASSPHRASE, current, next }, t.common_saved());

  const savePassword = async (next: string, current: string): Promise<PasswordSavedType> => {
    const done = await setPassword(hasPassword ? current : null, next);

    if (done) {
      editing = false;
    }

    return { done };
  };

  const removePassword = async (event: SubmitEvent): Promise<void> => {
    event.preventDefault();
    removingPassword = true;

    if (await setPassword(removal, null)) {
      removal = "";
    }

    removingPassword = false;
  };

  const lockNow = async (): Promise<void> => {
    locking = true;
    await run({ command: CommandName.LOCK });
    locking = false;
  };
</script>

<div bind:this={card} tabindex="-1" class="flex min-w-0 flex-col outline-none *:flex-1">
  {#if isTauri()}
    <Panel
      title={t.security_title()}
      description={hasPassword ? t.security_on_text() : t.security_off_text()}
    >
      {#snippet actions()}
        <Badge
          text={hasPassword ? t.security_on() : t.security_off()}
          meaning={hasPassword ? BadgeMeaning.ACTIVE : BadgeMeaning.OFF}
          icon={hasPassword ? IconName.LOCK : IconName.UNLOCK}
        />
      {/snippet}
      {#if !hasPassword || editing}
        <PasswordForm
          asksCurrent={hasPassword}
          minLength={coreLimits().passphrase_min_chars}
          rules={t.security_rules({ minLength: strong(coreLimits().passphrase_min_chars) })}
          label={hasPassword ? t.security_change() : t.security_enable()}
          busyLabel={hasPassword ? t.security_changing() : t.security_enabling()}
          onsave={savePassword}
          oncancel={editing ? () => (editing = false) : undefined}
        />
      {:else}
        <div class="flex flex-wrap gap-2">
          <ActionButton
            icon={IconName.LOCK}
            label={t.lock_now()}
            busyLabel={t.lock_locking()}
            busy={locking}
            disabled={false}
            variant={ButtonVariant.PRIMARY}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            onclick={lockNow}
          />
          <TextButton
            label={t.security_change()}
            icon={IconName.EDIT}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => (editing = true)}
          />
        </div>
        <form class="border-t pt-4" onsubmit={removePassword}>
          {#snippet removalInput()}
            <SecretInput id="pw-remove" bind:value={removal} autocomplete="current-password" />
          {/snippet}
          {#snippet removalAction()}
            <ActionButton
              icon={IconName.UNLOCK}
              label={t.security_disable()}
              busyLabel={t.common_removing()}
              busy={removingPassword}
              disabled={!removal}
              variant={ButtonVariant.DANGER}
              size={ButtonSize.MD}
              type={ButtonType.SUBMIT}
            />
          {/snippet}
          <FormField id="pw-remove" label={t.settings_vault_current()}>
            <FieldActions field={removalInput} actions={removalAction} />
          </FormField>
        </form>
      {/if}
    </Panel>
  {:else}
    <Panel title={t.auth_title()} description={passwordOrigin}>
      {#snippet actions()}
        <Badge text={t.security_on()} meaning={BadgeMeaning.ACTIVE} icon={IconName.LOCK} />
      {/snippet}

      {#if app.auth.password.origin === PasswordOrigin.CHOSEN}<DashboardPassword />{/if}
      {#if homeAssistant}
        {#if app.auth.ingress_trust}
          <p class="text-hint text-muted-foreground">
            {t.settings_dashboard_password_ingress_trust()}
          </p>
        {/if}
        {#if snapshot.home_assistant_slug}
          <HomeAssistantPageButton
            slug={snapshot.home_assistant_slug}
            page={HomeAssistantAppPage.CONFIG}
            label={t.settings_open_home_assistant_configuration()}
          />
        {/if}
      {:else}
        <p class="text-hint text-muted-foreground">
          <RichText
            text={app.auth.public
              ? t.security_access_public({ host: strong(location.host) })
              : t.security_access_local({ publicUrlVariable: code(PUBLIC_URL_ENV) })}
          />
        </p>
      {/if}
      {#if app.auth.via_header}
        {#if app.auth.header_user && app.auth.header_name}
          <p class="text-hint text-muted-foreground">
            <RichText
              text={t.security_header_signed_in_as({
                user: strong(app.auth.header_user),
                headerName: code(app.auth.header_name),
              })}
            />
          </p>
        {/if}
        <p class="text-hint text-muted-foreground">
          {app.auth.ingress_trust
            ? t.security_auto_lock_via_header_home_assistant()
            : t.security_auto_lock_via_header()}
        </p>
      {:else}
        <FormField
          id="set-auto-lock"
          label={t.settings_auto_lock()}
          hint={t.settings_auto_lock_hint()}
        >
          <Select
            id="set-auto-lock"
            value={draft.auto_lock}
            options={autoLocks}
            label={t.settings_auto_lock()}
            align={MenuAlign.LEFT}
            onchange={(value) => (draft.auto_lock = value)}
          />
        </FormField>
      {/if}
    </Panel>
  {/if}
</div>
