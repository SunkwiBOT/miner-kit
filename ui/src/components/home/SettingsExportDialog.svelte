<script lang="ts">
  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import {
    accountsFileName,
    SETTINGS_PARTS,
    settingsEntries,
    settingsFile,
    settingsFileName,
    type SettingsPart,
  } from "../../lib/accounts/settings-file";
  import { settingsPartLabel } from "../../lib/accounts/settings-part-labels";
  import { saveAccountSettingsFile, saveAccountsFile } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { VaultMode } from "../../lib/bindings/VaultMode";
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import { describeCode, toApiError } from "../../lib/errors/errors.utils";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { passwordLength } from "../../lib/passwords.utils";
  import { app } from "../../lib/state/app.svelte";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { failureToast, toast } from "../../lib/state/toasts";
  import { accountPerson, code, strong } from "../../lib/text.utils";
  import { SIGN_IN_ON_ONE_COMPUTER } from "../../platform/settings-file";
  import ActionButton from "../ui/ActionButton.svelte";
  import CheckList from "../ui/CheckList.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import SignInExportFields from "./SignInExportFields.svelte";

  type SettingsExportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: SettingsExportDialogPropsType = $props();

  const all = $derived(app.snapshot?.accounts ?? []);
  let picked = $state<string[] | null>(null);
  let parts = $state<readonly SettingsPart[]>(SETTINGS_PARTS);
  let saving = $state(false);
  let withSignIns = $state(false);
  // ! Where a sign-in lives on one computer only, the next renewal here would end the file's.
  let pausing = $state(true);
  let password = $state("");
  let confirm = $state("");
  let own = $state("");
  let ownError = $state<string>();

  const selected = $derived(picked ?? accounts.map((a) => a.id));

  // ! Whoever signed in with a password gives it again; a proxy's own sign-in has none to give.
  const asksOwn = $derived(
    !DEMO_MODE &&
      (isTauri() ? app.snapshot?.vault.mode === VaultMode.PASSPHRASE : !app.auth.via_header),
  );
  const minLength = $derived(app.snapshot?.limits.accounts_file_password_min_chars ?? 0);
  const mismatch = $derived(confirm !== "" && password !== confirm);
  const passwordReady = $derived(
    password === confirm && (password === "" || passwordLength(password) >= minLength),
  );
  const ready = $derived(
    selected.length > 0 &&
      (withSignIns ? passwordReady && (!asksOwn || own !== "") : parts.length > 0),
  );
  const clear = $derived(withSignIns && password === "");

  const include = (on: boolean): void => {
    withSignIns = on;
    pausing = true;
    password = "";
    confirm = "";
    own = "";
    ownError = undefined;
  };

  const close = (): void => {
    picked = null;
    parts = SETTINGS_PARTS;
    include(false);
    onclose();
  };

  const write = (chosen: AccountSnapshotType[], now: Date, name: string): Promise<string | null> =>
    withSignIns
      ? saveAccountsFile(
          {
            accounts: settingsEntries(chosen, parts),
            account_ids: chosen.map((a) => a.id),
            password: password || null,
            current_password: asksOwn ? own : null,
          },
          name,
        )
      : saveAccountSettingsFile(JSON.stringify(settingsFile(chosen, parts, now), null, 2), name);

  const OWN_PASSWORD_ERRORS: ReadonlySet<ErrorApiMessage> = new Set([
    ErrorApiMessage.WRONG_PASSWORD,
    ErrorApiMessage.WRONG_PASSPHRASE,
    ErrorApiMessage.TOO_MANY_ATTEMPTS,
  ]);

  // ! Those that were farming, once saved as paused.
  const pause = async (chosen: AccountSnapshotType[]): Promise<AccountSnapshotType[]> => {
    const farming = chosen.filter((a) => a.settings.enabled);
    const saved = await Promise.all(
      farming.map(({ id }) =>
        updateAccountSettings(id, (settings) => {
          settings.enabled = false;
        }),
      ),
    );

    return farming.filter((_, index) => saved[index]);
  };

  const save = async (): Promise<void> => {
    const now = new Date();
    const name = withSignIns ? accountsFileName(now) : settingsFileName(now);
    const title = withSignIns ? t.accounts_file_exported_title() : t.home_export_title();
    const chosen = all.filter((a) => selected.includes(a.id));

    saving = true;
    ownError = undefined;

    try {
      const path = await write(chosen, now, name);

      if (!path && isTauri()) {
        return;
      }

      const paused = withSignIns && SIGN_IN_ON_ONE_COMPUTER && pausing ? await pause(chosen) : [];
      const detail = { account: peopleMarkers(0, chosen.length), file: code(name) };
      const saved = path
        ? t.export_saved_to({ path: code(path) })
        : withSignIns
          ? t.accounts_file_exported_detail(detail)
          : t.home_export_detail(detail);

      const stopped = t.accounts_file_paused_here({
        account: peopleMarkers(chosen.length, paused.length),
        resume: strong(t.action_resume()),
      });

      toast(ToastKind.SUCCESS, title, {
        description: paused.length > 0 ? `${saved} ${stopped}` : saved,
        people: [...chosen, ...paused].map(accountPerson),
      });
      close();
    } catch (e: unknown) {
      const refusal = toApiError(e).code;

      if (OWN_PASSWORD_ERRORS.has(refusal)) {
        ownError = describeCode(refusal);
      } else {
        failureToast(e);
      }
    } finally {
      saving = false;
    }
  };
</script>

<Dialog
  {open}
  title={t.home_export_dialog()}
  wide={false}
  dismissible={true}
  dirty={password !== ""}
  busy={saving}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-4">
    <CheckList
      items={all.map((a) => ({
        value: a.id,
        label: accountName(a),
        image: accountPicture(a),
        hint: "",
        channel: null,
      }))}
      {selected}
      label={t.bulk_accounts()}
      allLabel={t.common_select_all()}
      noneLabel={t.common_select_none()}
      search={t.select_search()}
      empty=""
      onchange={(value) => (picked = value)}
    />
    <div class="flex flex-col" role="group" aria-label={t.home_export_sections()}>
      <span class="text-hint font-medium">{t.home_export_sections()}</span>
      {#each SETTINGS_PARTS as part (part)}
        <Setting
          title={settingsPartLabel(part)}
          checked={parts.includes(part)}
          disabled={false}
          onchange={(on) =>
            (parts = SETTINGS_PARTS.filter((other) =>
              other === part ? on : parts.includes(other),
            ))}
        />
      {/each}
      <Setting
        title={t.accounts_file_include()}
        description={t.accounts_file_include_hint()}
        checked={withSignIns}
        disabled={saving}
        onchange={include}
      />
    </div>
    {#if withSignIns}
      <SignInExportFields
        {asksOwn}
        {minLength}
        bind:own
        {ownError}
        bind:password
        bind:confirm
        {mismatch}
      />
      {#if SIGN_IN_ON_ONE_COMPUTER}
        <Setting
          title={t.accounts_file_pause()}
          description={t.accounts_file_pause_hint()}
          checked={pausing}
          disabled={saving}
          onchange={(on) => (pausing = on)}
        />
      {/if}
    {/if}
    <p class="text-hint text-muted-foreground">
      {withSignIns ? t.accounts_file_after() : t.home_export_hint()}
    </p>
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving}
      onclick={close}
    />
    <ActionButton
      icon={IconName.ARROW_DOWN_TO_LINE}
      label={clear ? t.accounts_file_export_clear() : t.home_export_action()}
      busyLabel={t.export_csv_downloading()}
      busy={saving}
      disabled={!ready}
      variant={clear ? ButtonVariant.DANGER : ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={save}
    />
  {/snippet}
</Dialog>
