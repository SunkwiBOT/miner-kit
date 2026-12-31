<script lang="ts">
  import { ImportLineStatus, maskToken } from "../../lib/accounts/token-import.utils";
  import type { TokenLineType } from "../../lib/accounts/token-import.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { tokenCheckNote } from "../../platform/tokens";
  import ImportLine from "./ImportLine.svelte";

  type ImportTokenLinePropsType = {
    line: TokenLineType;
    onremove: (() => void) | undefined;
  };

  let { line, onremove }: ImportTokenLinePropsType = $props();

  const STATUS_LABELS: Partial<Record<ImportLineStatus, () => string>> = {
    [ImportLineStatus.CHECKING]: () => t.import_tokens_status_pending(),
    [ImportLineStatus.VALID]: () => t.import_tokens_status_valid(),
    [ImportLineStatus.ALREADY_ADDED]: () => t.import_tokens_status_already_added(),
    [ImportLineStatus.REFRESHED]: () => t.import_tokens_status_refreshed(),
    [ImportLineStatus.DUPLICATE]: () => t.import_tokens_status_duplicate(),
    [ImportLineStatus.INVALID]: () => t.import_tokens_status_invalid(),
    [ImportLineStatus.NOT_IMPORTED]: () => t.import_tokens_status_not_imported(),
  };

  const label = $derived(
    line.status === ImportLineStatus.OTHER_ERROR
      ? (line.reason ?? "")
      : (STATUS_LABELS[line.status]?.() ?? ""),
  );
</script>

<ImportLine
  status={line.status}
  name={line.check?.display_name ?? (line.token ? maskToken(line.token) : "")}
  picture={line.check ? { url: line.check.avatar_url } : null}
  {label}
  note={line.check ? tokenCheckNote(line.check) : null}
  {onremove}
/>
