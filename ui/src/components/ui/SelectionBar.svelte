<script lang="ts">
  import type { Snippet } from "svelte";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import type { LiveTextType } from "../../lib/text.utils";
  import FloatingBar from "./FloatingBar.svelte";
  import LiveText from "./LiveText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { BarPhase } from "./floating-bar.constants";

  // ! Every « select / edit » mode's own bar, pinned to the page's bottom: what is ticked, the
  // actions on it, « Cancel » and « Done ». `count` says what is ticked, in the room
  // of the longest it can say (`liveSelection`).
  type SelectionBarPropsType = {
    chosen: number;
    total: number;
    count: LiveTextType;
    onall: (all: boolean) => void;
    actions: Snippet;
    oncancel: () => void;
    ondone: () => void;
    [data: `data-${string}`]: boolean | string;
  };

  let {
    chosen,
    total,
    count,
    onall,
    actions: onchosen,
    oncancel,
    ondone,
    ...data
  }: SelectionBarPropsType = $props();

  const all = $derived(total > 0 && chosen === total);
</script>

<FloatingBar
  phase={BarPhase.OPEN}
  asked={0}
  view="selection"
  alone={false}
  stacked={false}
  role="toolbar"
  aria-label={t.selection_actions()}
  data-selection-bar
  {...data}
>
  {#snippet say()}
    <label class="flex items-center gap-2">
      <Checkbox
        checked={all}
        indeterminate={chosen > 0 && !all}
        aria-label={t.common_select_all()}
        onCheckedChange={() => onall(!all)}
      />
      <LiveText live={count} class="whitespace-nowrap" />
    </label>
  {/snippet}
  {#snippet actions()}
    {@render onchosen()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.UNDO_CHANGES}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={oncancel}
    />
    <TextButton
      label={t.selection_done()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={ondone}
    />
  {/snippet}
</FloatingBar>
