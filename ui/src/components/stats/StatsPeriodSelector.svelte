<script lang="ts">
  import { HistoryRetention } from "../../lib/bindings/HistoryRetention";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { RETENTION_LABELS } from "../settings/settings.constants";
  import Segmented from "../ui/Segmented.svelte";
  import { STATS_PERIOD_LABELS, STATS_PERIODS } from "./stats.constants";
  import type { StatsPeriodDaysType } from "./stats.types";

  type StatsPeriodSelectorPropsType = {
    value: StatsPeriodDaysType;
    retention: HistoryRetention;
    retentionDays: number | null;
    onchange: (value: StatsPeriodDaysType) => void;
  };

  let { value, retention, retentionDays, onchange }: StatsPeriodSelectorPropsType = $props();

  // ! A period beyond retention stays selectable while it is already the
  // active one, so shrinking the retention never leaves the tab bar with no
  // active tab.
  const options = $derived(
    STATS_PERIODS.map((period) => ({
      value: String(period),
      label: STATS_PERIOD_LABELS[period](),
      disabled: retentionDays !== null && period > retentionDays && period !== value,
      tip: t.stats_period_disabled_retention({
        retention: strong(RETENTION_LABELS[retention]()),
      }),
    })),
  );
</script>

<Segmented
  value={String(value)}
  {options}
  label={t.stats_period_label()}
  onchange={(next) => {
    const period = STATS_PERIODS.find((candidate) => String(candidate) === next);

    if (period !== undefined) {
      onchange(period);
    }
  }}
/>
