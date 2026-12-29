<script lang="ts">
  import type { MinerKind } from "../../lib/bindings/MinerKind";
  import { MINER_ICONS, MINER_MEANINGS } from "../../lib/events/events.constants";
  import {
    MINING_BADGE_HINTS,
    MINING_BADGE_TEXTS,
    type MiningOfType,
  } from "../../lib/events/labels.utils";
  import Badge from "./Badge.svelte";

  type MiningBadgePropsType = { of: MiningOfType & { miner: MinerKind } };

  let { of }: MiningBadgePropsType = $props();
</script>

<Badge
  text={MINING_BADGE_TEXTS[of.miner](of)}
  meaning={MINER_MEANINGS[of.miner]}
  icon={MINER_ICONS[of.miner]}
  hint={MINING_BADGE_HINTS[of.miner](of)}
/>
