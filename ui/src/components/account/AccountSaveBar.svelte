<script lang="ts">
  import { untrack } from "svelte";

  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { editsOf, saveAccountEdits } from "../../lib/state/edits.svelte";
  import type { Page } from "../../lib/state/state.constants";
  import UnsavedBar from "../settings/UnsavedBar.svelte";

  // ! `page`: the page it is on, whose changes alone it saves.
  type AccountSaveBarPropsType = { account: AccountSnapshotType; page: Page };

  let { account, page }: AccountSaveBarPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    untrack(() => page),
  );
</script>

<UnsavedBar
  dirty={edits.differ(account.settings)}
  kept={true}
  invalid={false}
  oncancel={() => edits.clear()}
  onsave={() => saveAccountEdits(account, page)}
/>
