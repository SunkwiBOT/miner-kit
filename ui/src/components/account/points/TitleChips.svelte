<script lang="ts" generics="T extends { enabled: boolean }">
  import { tick, type Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { typedTitles } from "../../../lib/points/accepted-titles";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import Chip from "../../ui/Chip.svelte";
  import FormField from "../../ui/FormField.svelte";
  import Icon from "../../ui/Icon.svelte";
  import Tip from "../../ui/Tip.svelte";

  // ! A list of texts as chips: typed or pasted in, each turned off without being lost, or taken out.
  // `lead`: what a chip says before its text.
  type TitleChipsPropsType = {
    id: string;
    label: string;
    hint: string;
    error?: string;
    placeholder: string;
    items: T[];
    textOf: (item: T) => string;
    // ! The list with these texts, each once, in place of `items`.
    withTexts: (texts: string[]) => T[];
    lead?: Snippet<[T, number]>;
    below?: Snippet;
    onchange: (items: T[]) => void;
  };

  let {
    id,
    label,
    hint,
    error,
    placeholder,
    items,
    textOf,
    withTexts,
    lead,
    below,
    onchange,
  }: TitleChipsPropsType = $props();

  const limits = $derived(coreLimits());
  const full = $derived(items.length >= limits.bet_titles_max);

  const NAMED_LENGTH = 40;

  let field = $state<HTMLInputElement | null>(null);
  let list = $state<HTMLElement | null>(null);
  // ! The first title pasted or typed that no list can hold.
  let tooLong = $state("");

  const problem = $derived(
    tooLong
      ? t.titles_too_long({
          title: strong(`${tooLong.slice(0, NAMED_LENGTH)}…`),
          maximum: strong(limits.bet_title_max_length),
        })
      : full
        ? t.titles_maximum({ maximum: strong(limits.bet_titles_max) })
        : error,
  );

  // ! `pending` is written to the field itself: the same text twice would leave what was typed there.
  const add = (titles: string[], pending: string): void => {
    const held = titles.filter((title) => title.length <= limits.bet_title_max_length);

    tooLong = titles.find((title) => title.length > limits.bet_title_max_length) ?? "";

    if (held.length > 0) {
      onchange(withTexts(held).slice(0, limits.bet_titles_max));
    }

    if (field) {
      field.value = pending;
    }
  };

  const read = (text: string): void => {
    const { titles, pending } = typedTitles(text);

    add(titles, pending);
  };

  const finish = (text: string): void => {
    const last = text.trim().replace(/,$/u, "").trim();

    add(last === "" ? [] : [last], "");
  };

  // ! The field holds one title and a paste a whole list: read before the field cuts it.
  const paste = (input: HTMLInputElement, pasted: string): void => {
    const [from, to] = [input.selectionStart ?? 0, input.selectionEnd ?? 0];
    const text = `${input.value.slice(0, from)}${pasted}${input.value.slice(to)}`;

    read(/[\r\n]/u.test(pasted.trim()) ? `${text}\n` : text);
  };

  // ! The keyboard goes on to the title that takes its place, not back to the window's top.
  const remove = async (index: number): Promise<void> => {
    onchange(items.filter((_, at) => at !== index));
    await tick();

    const chips = [...(list?.querySelectorAll("[data-chip]") ?? [])];
    const next = chips[Math.min(index, chips.length - 1)];

    ([...(next?.querySelectorAll("button") ?? [])].at(-1) ?? field)?.focus();
  };
</script>

<FormField {id} {label} {hint} error={problem}>
  <div
    class={cn(
      "flex flex-wrap items-center gap-1.5 rounded-lg border border-input bg-input/30 p-1.5",
      "has-[input:focus-visible]:outline-2 has-[input:focus-visible]:-outline-offset-2 has-[input:focus-visible]:outline-ring has-[input:focus-visible]:outline-solid",
    )}
    bind:this={list}
    data-title-chips
  >
    {#each items as item, index (textOf(item))}
      {@const text = textOf(item)}
      <Chip
        name={text}
        class={item.enabled
          ? "bg-card"
          : "border-dashed border-muted-foreground/50 text-muted-foreground"}
        onremove={() => void remove(index)}
      >
        {@render lead?.(item, index)}
        <Tip text={item.enabled ? t.title_turn_off() : t.title_turn_on()}>
          {#snippet children(props)}
            <button
              {...props}
              type="button"
              class={cn(
                "inline-flex min-w-0 items-center gap-1.5 px-2 transition-colors hover:bg-accent focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring focus-visible:outline-solid",
                item.enabled ? "font-semibold" : "line-through",
              )}
              aria-pressed={item.enabled}
              data-title-chip={item.enabled ? "on" : "off"}
              onclick={() =>
                onchange(
                  items.map((one, at) => (at === index ? { ...one, enabled: !one.enabled } : one)),
                )}
            >
              {#if !item.enabled}<Icon name={IconName.SWITCH_OFF} size={14} />{/if}
              <span class="truncate" translate="no">{text}</span>
            </button>
          {/snippet}
        </Tip>
      </Chip>
    {/each}
    <input
      bind:this={field}
      {id}
      class="h-8 min-w-32 flex-1 bg-transparent px-1.5 text-base outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed md:text-sm"
      {placeholder}
      maxlength={limits.bet_title_max_length}
      autocomplete="off"
      disabled={full}
      oninput={(event) => {
        // ! An input method is still writing the word: a comma of its own may be part of it.
        if (!(event instanceof InputEvent && event.isComposing)) {
          read(event.currentTarget.value);
        }
      }}
      oncompositionend={(event) => read(event.currentTarget.value)}
      onkeydown={(event) => {
        if (event.key === "Enter" && !event.isComposing) {
          event.preventDefault();
          finish(event.currentTarget.value);
        }
      }}
      onpaste={(event) => {
        event.preventDefault();
        paste(event.currentTarget, event.clipboardData?.getData("text") ?? "");
      }}
      onblur={(event) => finish(event.currentTarget.value)}
    />
  </div>
  {@render below?.()}
</FormField>
