<script lang="ts">
  import type { RepeatType } from "../../lib/journal/journal.utils";
  import { TIME_RANGE_SEPARATOR } from "../../lib/requests/requests.constants";
  import {
    formatClock,
    formatClockWithSeconds,
    formatDate,
    untilText,
  } from "../../lib/time/time.utils";
  import Value from "../ui/Value.svelte";

  // ! `stacked`: the date over its time, the narrowest a table's column can be.
  type EntryTimePropsType = {
    at: string;
    repeat: RepeatType | undefined;
    seconds: boolean;
    stacked: boolean;
  };

  let { at, repeat, seconds, stacked }: EntryTimePropsType = $props();

  const clock = $derived(seconds ? formatClockWithSeconds(at) : formatClock(at));
</script>

<span class={stacked ? "flex flex-col" : undefined}>
  {#if stacked}<Value text={formatDate(at, true)} />{/if}
  <span>
    <time datetime={at}>
      <Value text={stacked ? clock : `${formatDate(at, true)} ${clock}`} />
    </time>{#if repeat}{TIME_RANGE_SEPARATOR}<time datetime={repeat.until}>
        <Value text={untilText(at, repeat.until)} />
      </time>{/if}
  </span>
</span>
