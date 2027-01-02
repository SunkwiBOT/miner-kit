<script lang="ts">
  import type { SkipTotalType } from "../../../lib/bindings/SkipTotalType";
  import { noBetReason } from "../../../lib/events/event-text.utils";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { skipsByReason } from "../../../lib/points/strategies";
  import RichText from "../../ui/RichText.svelte";
  import Value from "../../ui/Value.svelte";

  // ! How many predictions had no bet for each reason, the most frequent first.
  type SkipTotalsPropsType = { skips: readonly SkipTotalType[]; login: string | undefined };

  let { skips, login }: SkipTotalsPropsType = $props();

  const rows = $derived(
    skipsByReason(skips).map((total) => ({
      ...total,
      reason: noBetReason({ skip: total.skip }, login) ?? "",
    })),
  );
</script>

<section class="flex flex-col gap-2 rounded-lg border px-4 py-3" data-skip-totals>
  <h4 class="text-sm font-medium">{t.bets_skips()}</h4>
  <ul class="m-0 flex list-none flex-col gap-1.5 p-0 text-hint">
    {#each rows as { skip, count, reason } (skip)}
      <li class="flex items-baseline justify-between gap-4" data-skip-total={skip}>
        <span class="inline-block text-muted-foreground first-letter:uppercase">
          <RichText text={reason} />
        </span>
        <Value text={number(count)} />
      </li>
    {/each}
  </ul>
</section>
