<script lang="ts">
  import {
    ACCOUNT_STATE_ICONS,
    ACCOUNT_STATE_MEANINGS,
  } from "../../lib/accounts/account-state.constants";
  import { AccountState } from "../../lib/bindings/AccountState";
  import { accountState } from "../../lib/accounts/account-state.utils";
  import {
    accountStateHint,
    accountStateLabel,
    activeMinerGroups,
  } from "../../lib/accounts/accounts.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { MINER_ICONS, MINER_MEANINGS } from "../../lib/events/events.constants";
  import { MINING_BADGE_HINTS, miningBadgeText } from "../../lib/events/labels.utils";
  import { ticker } from "../../lib/state/ticker.svelte";
  import Badge from "./Badge.svelte";

  // ! `iconOnly`: the badges with no room for their words, `farmed` counting from the last of those
  // that say what the account farms.
  type AccountStatusBadgesPropsType = {
    account: AccountSnapshotType;
    iconOnly?: { farmed: number; state: boolean };
  };

  let { account, iconOnly }: AccountStatusBadgesPropsType = $props();

  const current = $derived(accountState(account, ticker.now));

  const miners = $derived(current === AccountState.PAUSED ? [] : activeMinerGroups(account));
</script>

{#each miners as kinds, index (kinds.join())}<Badge
    text={miningBadgeText(kinds, account.settings)}
    meaning={MINER_MEANINGS[kinds[0]]}
    icon={MINER_ICONS[kinds[0]]}
    hint={kinds.map((kind) => MINING_BADGE_HINTS[kind]({ settings: account.settings }))}
    iconOnly={index >= miners.length - (iconOnly?.farmed ?? 0)}
  />{/each}
{#if miners.length === 0 || current === AccountState.ERROR || current === AccountState.WARNING}
  <Badge
    text={accountStateLabel(account, current, ticker.now)}
    meaning={ACCOUNT_STATE_MEANINGS[current]}
    icon={ACCOUNT_STATE_ICONS[current]}
    hint={accountStateHint(account, current, ticker.now)}
    wraps
    iconOnly={iconOnly?.state}
  />
{/if}
