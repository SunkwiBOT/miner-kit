<script lang="ts">
  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import { app } from "../../lib/state/app.svelte";
  import {
    holdsSignIns,
    type MovedAccountRowType,
    planAccountsImport,
    planSettingsImport,
    type SettingsPart,
    type UnusableFileProblem,
  } from "../../lib/accounts/settings-file";
  import { settingsPartLabel } from "../../lib/accounts/settings-part-labels";
  import { openAccountsFile, startImportAccounts } from "../../lib/api/client";
  import type { AccountsFileOpeningType } from "../../lib/bindings/AccountsFileOpeningType";
  import { AccountsFileProblem } from "../../lib/bindings/AccountsFileProblem";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { ImportTokenOutcomeKind } from "../../lib/bindings/ImportTokenOutcomeKind";
  import type { ImportTokenOutcomeType } from "../../lib/bindings/ImportTokenOutcomeType";
  import { ImportTokensFlowStatus } from "../../lib/bindings/ImportTokensFlowStatus";
  import { listAll } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import { announceChange, settingsImported } from "../../lib/state/bulk.svelte";
  import type { AccountChangeType } from "../../lib/state/bulk.utils";
  import { realBetsAgreed } from "../../lib/state/real-bets.svelte";
  import { refresh, run } from "../../lib/state/session";
  import { failureToast } from "../../lib/state/toasts";
  import { code, strong } from "../../lib/text.utils";
  import OwnChannelLeftOut from "../account/OwnChannelLeftOut.svelte";
  import StrategiesLost from "../account/StrategiesLost.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import CheckList from "../ui/CheckList.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import AccountsImportChoice from "./AccountsImportChoice.svelte";
  import AccountsImportResult from "./AccountsImportResult.svelte";
  import FilePasswordDialog from "./FilePasswordDialog.svelte";

  // ! A file of settings read onto the accounts chosen on the Home, or of accounts with their
  // sign-in: what it brings to each shows before anything is saved.
  type SettingsImportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    // ! Whether the user ticked these accounts, or opened it to add some: a file of settings alone
    // then goes to the accounts it names, never to all of them.
    chosen: boolean;
    onclose: () => void;
  };

  let { open, accounts, chosen, onclose }: SettingsImportDialogPropsType = $props();

  const PROBLEMS: Record<UnusableFileProblem, () => string> = {
    [AccountsFileProblem.NOT_JSON]: () => t.home_import_not_json(),
    [AccountsFileProblem.NOT_OURS]: () => t.home_import_not_ours(),
    [AccountsFileProblem.NEWER]: () => t.accounts_file_newer(),
    [AccountsFileProblem.DAMAGED]: () => t.home_import_damaged(),
    [AccountsFileProblem.TOO_LARGE]: () => t.accounts_file_too_large(),
  };

  const PENDING: ImportTokenOutcomeType = { status: ImportTokenOutcomeKind.PENDING };

  type OpenedFileType = Extract<AccountsFileOpeningType<AccountSettingsType>, { status: "OPENED" }>;

  let input = $state<HTMLInputElement>();
  let fileName = $state("");
  let text = $state("");
  let picked = $state<string[] | null>(null);
  let applying = $state(false);

  // ! What the app found in a file with sign-ins; its password stays here until the import is sent.
  let opened = $state.raw<OpenedFileType | null>(null);
  let filePassword = $state<string | null>(null);
  let opening = $state(false);
  let asking = $state(false);
  let wrong = $state(false);
  let refused = $state<UnusableFileProblem | null>(null);

  let pickedMoved = $state<string[] | null>(null);
  let replaceSettings = $state(false);

  // ! The accounts sent, the ones the running import holds in its order, and what a former one
  // answered for the others.
  let sent = $state.raw<MovedAccountRowType[]>([]);
  let flow = $state.raw<{ id: string; accounts: string[] } | null>(null);
  let settled = $state.raw<ReadonlyMap<string, ImportTokenOutcomeType>>(new Map());

  const fresh = $derived(
    app.snapshot && {
      newStreamer: app.snapshot.new_streamer,
      newStrategy: app.snapshot.new_strategy,
    },
  );
  const plan = $derived(
    text && fresh && !opening && !asking && !opened && !refused
      ? planSettingsImport(text, accounts, fresh)
      : null,
  );
  const moved = $derived(
    opened && fresh && flow === null
      ? planAccountsImport(
          opened.accounts,
          opened.sign_ins,
          opened.new_account,
          app.snapshot?.accounts ?? [],
          fresh,
        )
      : null,
  );
  const problem = $derived(
    refused ??
      (opened && flow === null && moved === null
        ? AccountsFileProblem.DAMAGED
        : (plan?.problem ?? null)),
  );

  const rows = $derived(plan && plan.problem === null ? plan.rows : []);
  const selected = $derived(
    picked ??
      rows.filter((row) => row.changes && (chosen || row.named)).map((row) => row.account.id),
  );

  // ! Ticked at first: every account to add, and those here already waiting for a sign-in.
  const selectedMoved = $derived(
    pickedMoved ??
      (moved?.rows ?? [])
        .filter(({ here }) => here === null || here.status === AccountStatus.LOGIN_REQUIRED)
        .map(({ signIn }) => signIn.id),
  );
  const settingsToReplace = $derived(
    replaceSettings
      ? (moved?.rows ?? []).filter(({ here, changes }) => here !== null && changes)
      : [],
  );
  const takes = (settings: AccountSettingsType): AccountChangeType[] => [
    (own) => Object.assign(own, settings),
  ];
  // ! The accounts already here whose settings the file replaces.
  const replaced = $derived(
    moved
      ? settingsToReplace.flatMap(({ here, settings }) =>
          here ? [{ account: here, changes: takes(settings) }] : [],
        )
      : rows
          .filter((row) => selected.includes(row.account.id))
          .map((row) => ({ account: row.account, changes: takes(row.settings) })),
  );
  const touched = $derived(
    new Set([...selectedMoved, ...settingsToReplace.map(({ signIn }) => signIn.id)]).size,
  );
  const partsShown = $derived<string[]>([
    ...(plan && plan.problem === null ? plan.parts : (moved?.parts ?? [])).map(
      (part: SettingsPart) => settingsPartLabel(part),
    ),
    ...(moved ? [t.accounts_file_sign_in()] : []),
  ]);

  const answer = $derived(
    flow && app.snapshot?.import?.flow_id === flow.id ? app.snapshot.import : null,
  );
  const running = $derived(answer?.status === ImportTokensFlowStatus.RUNNING);
  const outcomes = $derived(
    sent.map((row) => {
      const index = flow?.accounts.indexOf(row.signIn.id) ?? -1;

      return { row, outcome: answer?.lines[index] ?? settled.get(row.signIn.id) ?? PENDING };
    }),
  );
  const added = $derived(
    outcomes.flatMap(({ outcome }) =>
      outcome.status === ImportTokenOutcomeKind.IMPORTED && !outcome.refreshed
        ? [outcome.account_id]
        : [],
    ),
  );
  const failed = $derived(
    outcomes.filter(
      ({ outcome }) =>
        outcome.status === ImportTokenOutcomeKind.FAILED ||
        outcome.status === ImportTokenOutcomeKind.PENDING,
    ),
  );

  const applyLabel = (count: number): string =>
    chosen
      ? t.bulk_apply({ changeCount: strong(count) })
      : t.accounts_file_import_action({ accountCount: strong(count) });

  const forget = (): void => {
    text = "";
    picked = null;
    opened = null;
    filePassword = null;
    asking = false;
    wrong = false;
    refused = null;
    pickedMoved = null;
    replaceSettings = false;
    sent = [];
    flow = null;
    settled = new Map();
  };

  const close = (): void => {
    if (answer) {
      void run({
        command: running ? CommandName.CANCEL_IMPORT_TOKENS : CommandName.DISMISS_IMPORT_TOKENS,
      });
    }

    fileName = "";
    forget();
    onclose();
  };

  const openFile = async (password: string | null): Promise<void> => {
    opening = true;

    try {
      const answered = await openAccountsFile({ content: text, password });

      if (answered.status === "OPENED") {
        opened = answered;
        filePassword = password;
        asking = false;
      } else if (answered.problem === AccountsFileProblem.PASSWORD_REQUIRED) {
        asking = true;
      } else if (answered.problem === AccountsFileProblem.WRONG_PASSWORD) {
        wrong = true;
      } else {
        refused = answered.problem;
        asking = false;
      }
    } catch (e: unknown) {
      failureToast(e);

      if (!asking) {
        forgetFile();
      }
    } finally {
      opening = false;
    }
  };

  // ! Closed without its password, the window asks for a file again.
  const forgetFile = (): void => {
    fileName = "";
    forget();
  };

  const read = async (from: HTMLInputElement): Promise<void> => {
    const file = from.files?.[0];

    // ! Emptied, or a browser says nothing of the same file chosen again once corrected.
    from.value = "";

    if (!file) {
      return;
    }

    forget();
    fileName = file.name;

    if (file.size > (app.snapshot?.limits.accounts_file_max_bytes ?? 0)) {
      refused = AccountsFileProblem.TOO_LARGE;

      return;
    }

    text = await file.text();

    if (holdsSignIns(text)) {
      await openFile(null);
    }
  };

  const send = async (toImport: MovedAccountRowType[]): Promise<void> => {
    const answered = new Map(outcomes.map(({ row, outcome }) => [row.signIn.id, outcome]));
    const started = await startImportAccounts({
      content: text,
      password: filePassword,
      accounts: toImport.map(({ signIn, here, settings }) => ({
        id: signIn.id,
        ...(here === null && { settings }),
      })),
    });

    // ! The snapshot that tells how it goes first: until then nothing would say it runs.
    await refresh();

    if (sent.length === 0) {
      sent = toImport;
    }

    settled = answered;
    flow = { id: started.flow_id, accounts: toImport.map(({ signIn }) => signIn.id) };
  };

  const attempt = async (work: () => Promise<void>): Promise<void> => {
    applying = true;

    try {
      await work();
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      applying = false;
    }
  };

  const importAccounts = (): Promise<void> =>
    attempt(async () => {
      const toImport = (moved?.rows ?? []).filter(({ signIn }) =>
        selectedMoved.includes(signIn.id),
      );
      const agreed = await realBetsAgreed(replaced);

      if (!agreed) {
        return;
      }

      const saved = await Promise.all(
        settingsToReplace.map(({ here, settings }) =>
          updateAccountSettings(here?.id ?? "", (own) => Object.assign(own, settings)),
        ),
      );
      const changed = settingsToReplace.flatMap(({ here }, index) =>
        here && saved[index] ? [here.id] : [],
      );

      if (changed.length > 0) {
        announceChange(changed, settingsImported);
      }

      if (toImport.length > 0) {
        await send(toImport);
      } else if (changed.length === settingsToReplace.length) {
        close();
      }
    });

  const start = (): Promise<void> =>
    attempt(async () => {
      const saved = await Promise.all(
        added.map((id) =>
          updateAccountSettings(id, (settings) => {
            settings.enabled = true;
          }),
        ),
      );

      if (saved.every(Boolean)) {
        close();
      }
    });

  const apply = async (): Promise<void> => {
    const targets = rows.filter((row) => selected.includes(row.account.id));

    applying = true;

    const agreed = await realBetsAgreed(replaced);

    if (!agreed) {
      applying = false;

      return;
    }

    const saved = await Promise.all(
      targets.map((row) =>
        updateAccountSettings(row.account.id, (settings) => Object.assign(settings, row.settings)),
      ),
    );
    const sources = targets.filter((_, index) => saved[index]).map((row) => row.account.id);

    applying = false;

    if (sources.length > 0) {
      announceChange(sources, settingsImported);
    }

    if (sources.length === targets.length) {
      close();
    } else {
      picked = targets.map((row) => row.account.id).filter((id) => !sources.includes(id));
    }
  };
</script>

<Dialog
  {open}
  title={chosen ? t.home_import_title() : t.accounts_file_import()}
  wide={false}
  dismissible={true}
  dirty={text !== "" && flow === null}
  busy={applying || opening || running}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-3 text-hint">
    {#if flow}
      <AccountsImportResult
        rows={outcomes}
        {running}
        paused={added.length > 0}
        onsignin={() => {
          close();
          app.loginDialog = true;
        }}
      />
    {:else}
      <p class="text-muted-foreground">
        <RichText
          text={(chosen ? t.home_import_hint : t.accounts_file_import_hint)({
            exportLabel: strong(t.home_bulk_export()),
          })}
        />
      </p>
      <div class="flex flex-wrap items-center gap-2">
        <input
          bind:this={input}
          class="hidden"
          type="file"
          accept="application/json,.json"
          onchange={(event) => void read(event.currentTarget)}
        />
        <TextButton
          label={t.home_import_choose()}
          icon={IconName.UPLOAD}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={applying || opening}
          onclick={() => input?.click()}
        />
        {#if fileName}<RichText text={code(fileName)} />{/if}
      </div>
    {/if}
    {#if problem}
      <Notice tone={NoticeTone.DANGER} text={PROBLEMS[problem]()} />
    {/if}
    {#if partsShown.length > 0}
      <p class="text-muted-foreground" data-import-parts>
        <RichText text={t.home_import_parts({ parts: listAll(partsShown.map(strong)) })} />
      </p>
    {/if}
    {#if moved}
      <AccountsImportChoice
        rows={moved.rows}
        settings={moved.parts.length > 0}
        bind:selected={() => selectedMoved, (value) => (pickedMoved = value)}
        bind:replaceSettings
        disabled={applying}
      />
    {:else if plan && plan.problem === null}
      <CheckList
        items={rows.map((row) => ({
          value: row.account.id,
          label: accountName(row.account),
          image: accountPicture(row.account),
          hint: row.changes
            ? t.home_import_from({ account: strong(row.source) })
            : t.bulk_nothing_to_change(),
          channel: null,
          disabled: !row.changes,
        }))}
        {selected}
        label={t.bulk_accounts()}
        allLabel={t.common_select_all()}
        noneLabel={t.common_select_none()}
        search={t.select_search()}
        empty={chosen ? t.home_import_no_match() : t.accounts_file_no_sign_in()}
        onchange={(value) => (picked = value)}
      />
      <OwnChannelLeftOut
        accounts={rows.filter((row) => row.ownLeftOut).map((row) => row.account)}
      />
      {#if plan.skipped.length > 0}
        <p class="text-muted-foreground">
          <RichText text={t.home_import_skipped({ names: listAll(plan.skipped.map(strong)) })} />
        </p>
      {/if}
    {/if}
    {#if !flow}<StrategiesLost targets={replaced} />{/if}
  </div>
  {#snippet footer()}
    {#if flow}
      {#if !running && failed.length > 0}
        <TextButton
          label={t.import_tokens_retry_failed()}
          icon={IconName.REFRESH}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={applying}
          onclick={() => attempt(() => send(failed.map(({ row }) => row)))}
        />
      {/if}
      <TextButton
        label={running ? t.import_tokens_cancel() : t.common_close()}
        icon={IconName.X}
        variant={running || added.length > 0 ? ButtonVariant.OUTLINE : ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={applying}
        onclick={running ? () => run({ command: CommandName.CANCEL_IMPORT_TOKENS }) : close}
      />
      {#if !running && added.length > 0}
        <ActionButton
          icon={IconName.PLAY}
          label={t.login_setup_finish()}
          widest={[]}
          busyLabel={t.login_setup_starting()}
          busy={applying}
          disabled={false}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          onclick={start}
        />
      {/if}
    {:else}
      <TextButton
        label={t.common_cancel()}
        icon={IconName.X}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={applying}
        onclick={close}
      />
      {#if moved}
        <ActionButton
          icon={IconName.CHECK}
          label={t.accounts_file_import_action({ accountCount: strong(touched) })}
          widest={[t.accounts_file_import_action({ accountCount: strong(moved.rows.length) })]}
          busyLabel={t.bulk_applying()}
          busy={applying}
          disabled={touched === 0}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          onclick={importAccounts}
        />
      {:else}
        <ActionButton
          icon={IconName.CHECK}
          label={applyLabel(selected.length)}
          widest={[applyLabel(rows.length)]}
          busyLabel={t.bulk_applying()}
          busy={applying}
          disabled={selected.length === 0}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          onclick={apply}
        />
      {/if}
    {/if}
  {/snippet}
</Dialog>

<FilePasswordDialog
  open={open && asking}
  busy={opening}
  {wrong}
  onsubmit={(password) => {
    wrong = false;
    void openFile(password);
  }}
  onclose={forgetFile}
/>
