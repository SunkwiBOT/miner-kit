<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { accountPerson, personMarker } from "../../lib/text.utils";
  import RichText from "../ui/RichText.svelte";

  // ! Said before a copied list or a file is applied: the accounts whose own channel it holds.
  type OwnChannelLeftOutPropsType = { accounts: AccountSnapshotType[] };

  let { accounts }: OwnChannelLeftOutPropsType = $props();
</script>

{#each accounts as account (account.id)}
  <p class="text-hint text-muted-foreground" data-own-channel-left-out={account.login}>
    <RichText
      text={t.own_channel_left_out({ account: personMarker(0) })}
      people={[accountPerson(account)]}
    />
  </p>
{/each}
