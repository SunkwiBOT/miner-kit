<script lang="ts">
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import type { RepeatType } from "../../lib/journal/journal.utils";
  import { GROUP_COUNT_PREFIX } from "../../lib/requests/requests.constants";
  import { strong } from "../../lib/text.utils";
  import { formatClock, untilText } from "../../lib/time/time.utils";
  import Badge from "../ui/Badge.svelte";
  import RichText from "../ui/RichText.svelte";

  type RepeatBadgePropsType = { at: string; repeat: RepeatType };

  let { at, repeat }: RepeatBadgePropsType = $props();

  const count = $derived(
    strong(`${GROUP_COUNT_PREFIX}${number(repeat.count)}${repeat.partial ? "+" : ""}`),
  );
  const hint = $derived(
    t.journal_repeat_hint({
      count,
      from: strong(formatClock(at)),
      to: strong(untilText(at, repeat.until)),
    }),
  );
</script>

<Badge text={count} meaning={BadgeMeaning.COUNT} {hint} />
<span class="sr-only"><RichText text={hint} /></span>
