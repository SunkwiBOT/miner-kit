<script lang="ts">
  import { untrack } from "svelte";

  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { leave, leaving, stay } from "../../lib/state/leaving.svelte";
  import { overlay } from "../../lib/state/overlay.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import DiscardDialog from "../ui/DiscardDialog.svelte";
  import FloatingBar from "../ui/FloatingBar.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { ASKED_MS, BarPhase, SAVED_MS } from "../ui/floating-bar.constants";
  import { PHASE_WORDS, UnsavedWords } from "./unsaved-bar.constants";

  // ! Always rendered: it opens while the page is `dirty`, says how the save ended and leaves by itself.
  type UnsavedBarPropsType = {
    dirty: boolean;
    // ! The page finds its changes again when one comes back to it: leaving it loses nothing.
    kept: boolean;
    // ! A field holding a value it cannot save: only Cancel is left.
    invalid: boolean;
    oncancel: () => void;
    // ! Whether everything was saved.
    onsave: () => Promise<boolean>;
  };

  let { dirty, kept, invalid, oncancel, onsave }: UnsavedBarPropsType = $props();

  let saving = $state(false);
  let saved = $state(false);
  let failed = $state(false);
  let asked = $state(0);

  const phase = $derived.by(() => {
    if (saving) {
      return BarPhase.SAVING;
    }

    if (!dirty) {
      return saved ? BarPhase.SAVED : BarPhase.CLOSED;
    }

    if (asked > 0) {
      return BarPhase.ASKED;
    }

    return failed ? BarPhase.FAILED : BarPhase.OPEN;
  });

  const words = $derived(PHASE_WORDS[phase] ?? UnsavedWords.UNSAVED);

  const save = async (): Promise<void> => {
    saving = true;
    failed = false;
    asked = 0;

    const done = await onsave();

    saving = false;
    saved = done;
    failed = !done;
  };

  const cancel = (): void => {
    failed = false;
    asked = 0;
    oncancel();
  };

  $effect(() => {
    if (dirty) {
      overlay.unsaved = true;
      overlay.lost = !kept;

      return () => {
        overlay.unsaved = false;
        overlay.lost = false;
      };
    }
  });

  let called = leaving.asked;

  $effect(() => {
    if (leaving.asked !== called) {
      called = leaving.asked;

      if (untrack(() => dirty)) {
        asked = untrack(() => asked) + 1;
      }
    }
  });

  $effect(() => {
    if (asked > 0) {
      const timer = setTimeout(() => (asked = 0), ASKED_MS);

      return () => clearTimeout(timer);
    }
  });

  $effect(() => {
    if (saved) {
      const timer = setTimeout(() => (saved = false), SAVED_MS);

      return () => clearTimeout(timer);
    }
  });
</script>

{#snippet sentence(words: UnsavedWords)}
  {#if words === UnsavedWords.UNSAVED}
    {t.settings_unsaved()}
  {:else if words === UnsavedWords.SAVED}
    {t.common_saved()}
  {:else if words === UnsavedWords.FAILED}
    <RichText text={t.settings_save_failed()} />
  {:else}
    {t.settings_unsaved_asked()}
  {/if}
{/snippet}

<!-- ! There before the bar and after it: a screen reader hears each state once. -->
<span class="sr-only" aria-live="polite" data-bar-status>
  {#if phase !== BarPhase.CLOSED}{@render sentence(words)}{/if}
</span>

<FloatingBar
  {phase}
  {asked}
  view={words}
  alone={phase === BarPhase.SAVED}
  stacked={true}
  data-unsaved-bar
>
  {#snippet say(shown)}
    <span class="grid size-4 shrink-0 place-items-center" aria-hidden="true">
      {#if shown === UnsavedWords.UNSAVED}
        <span class="size-2 rounded-full bg-warning-emphasis"></span>
      {:else if shown === UnsavedWords.SAVED}
        <span class="text-success-foreground"><Icon name={IconName.CHECK} size={16} /></span>
      {:else if shown === UnsavedWords.FAILED}
        <span class="text-destructive-foreground"><Icon name={IconName.ALERT} size={16} /></span>
      {:else}
        <span class="text-warning-emphasis"><Icon name={IconName.ALERT} size={16} /></span>
      {/if}
    </span>
    <!-- ! Read out by the region below. -->
    <span class="min-w-0 text-foreground" aria-hidden="true">{@render sentence(shown)}</span>
  {/snippet}
  {#snippet actions()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.UNDO_CHANGES}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving || saved}
      class="@max-[40rem]:h-10"
      onclick={cancel}
    />
    <ActionButton
      icon={IconName.SAVE}
      label={t.common_save()}
      busyLabel={t.common_saving()}
      busy={saving || saved}
      disabled={invalid}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      class="@max-[40rem]:h-10"
      onclick={save}
    />
  {/snippet}
</FloatingBar>

<DiscardDialog open={dirty && !kept && leaving.go !== null} onkeep={stay} ondiscard={leave} />
