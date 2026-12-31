<script lang="ts">
  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import type { MovedAccountRowType } from "../../lib/accounts/settings-file";
  import { ImportLineStatus } from "../../lib/accounts/token-import.utils";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { ImportTokenOutcomeKind } from "../../lib/bindings/ImportTokenOutcomeKind";
  import type { ImportTokenOutcomeType } from "../../lib/bindings/ImportTokenOutcomeType";
  import { describeCode } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { strong } from "../../lib/text.utils";
  import ImportLine from "../accounts/ImportLine.svelte";
  import RichText from "../ui/RichText.svelte";

  type AccountsImportResultPropsType = {
    rows: { row: MovedAccountRowType; outcome: ImportTokenOutcomeType }[];
    running: boolean;
    // ! Whether some of them wait, paused, for the user to start them.
    paused: boolean;
    onsignin: () => void;
  };

  let { rows, running, paused, onsignin }: AccountsImportResultPropsType = $props();

  const waits = ({ status }: ImportTokenOutcomeType): boolean =>
    status === ImportTokenOutcomeKind.PENDING || status === ImportTokenOutcomeKind.CHECKING;

  type SaidType = {
    status: ImportLineStatus;
    label: string;
    note: string | null;
    // ! The file's sign-in has ended: only a new one signs the account in.
    ended?: boolean;
  };

  // ! Neither the file's sign-in nor one here works any more.
  const endedForGood = (): SaidType => ({
    status: ImportLineStatus.SIGN_IN_AGAIN,
    label: t.status_login_required(),
    note: t.accounts_file_ended(),
    ended: true,
  });

  const said = (outcome: ImportTokenOutcomeType, row: MovedAccountRowType): SaidType => {
    switch (outcome.status) {
      case ImportTokenOutcomeKind.IMPORTED:
        return outcome.refreshed
          ? {
              status: ImportLineStatus.REFRESHED,
              label: t.import_tokens_status_refreshed(),
              note: null,
            }
          : { status: ImportLineStatus.VALID, label: t.accounts_file_added(), note: null };
      case ImportTokenOutcomeKind.SIGN_IN_AGAIN:
        return endedForGood();
      case ImportTokenOutcomeKind.FAILED:
        if (
          outcome.problem === ErrorApiMessage.INVALID_TOKEN &&
          row.here?.status === AccountStatus.LOGIN_REQUIRED
        ) {
          return endedForGood();
        }

        return row.here && outcome.problem === ErrorApiMessage.INVALID_TOKEN
          ? {
              status: ImportLineStatus.NOT_IMPORTED,
              label: t.accounts_file_row_kept(),
              note: t.accounts_file_ended_kept(),
            }
          : {
              status: ImportLineStatus.OTHER_ERROR,
              label: t.import_tokens_status_not_imported(),
              note: describeCode(outcome.problem),
            };
      default:
        return running
          ? {
              status: ImportLineStatus.CHECKING,
              label: t.import_tokens_status_pending(),
              note: null,
            }
          : {
              status: ImportLineStatus.NOT_IMPORTED,
              label: t.import_tokens_status_not_imported(),
              note: null,
            };
    }
  };
</script>

{#if running}
  <span class="text-muted-foreground tabular-nums" aria-live="polite">
    <RichText
      text={t.import_tokens_importing_progress({
        done: strong(rows.filter(({ outcome }) => !waits(outcome)).length),
        total: strong(rows.length),
      })}
    />
  </span>
{:else if paused}
  <p>{t.accounts_file_paused_hint()}</p>
{/if}
<ul class="m-0 flex flex-col gap-1.5" data-accounts-import-result>
  {#each rows as { row, outcome } (row.signIn.id)}
    {@const { ended, ...line } = said(outcome, row)}
    <ImportLine
      {...line}
      action={ended && !running
        ? { label: t.accounts_login_again(), icon: IconName.LOG_IN, run: onsignin }
        : undefined}
      name={accountName(row.here ?? row.signIn)}
      picture={{ url: row.here ? accountPicture(row.here) : row.signIn.avatar_url }}
      onremove={undefined}
    />
  {/each}
</ul>
