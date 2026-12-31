<script lang="ts" module>
  export type CheckItemType = {
    value: string;
    label: string;
    image: string | undefined;
    hint: string;
    channel: { live: boolean } | null;
    disabled?: boolean;
  };
</script>

<script lang="ts">
  import { untrack } from "svelte";

  import TextButton from "./TextButton.svelte";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { cn } from "$lib/utils";
  import Avatar from "./Avatar.svelte";
  import ChannelAvatar from "./ChannelAvatar.svelte";
  import EmptyState from "./EmptyState.svelte";
  import LiveText from "./LiveText.svelte";
  import RichText from "./RichText.svelte";
  import SearchField from "./SearchField.svelte";
  import SearchNoResult from "./SearchNoResult.svelte";
  import { selectedCount, tickedFirst } from "./selection.utils";
  import { AvatarSize } from "./picture.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { matchesSearch, normalizeSearch } from "../../lib/search/search.utils";
  import { edgeFade } from "./edge-fade.utils";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES, WINDOW_LIST_CLASSES } from "./ui.constants";

  type CheckListPropsType = {
    items: CheckItemType[];
    selected: string[];
    label: string;
    allLabel: string;
    noneLabel: string;
    // ! What the search field over the list asks for.
    search: string;
    empty: string;
    onchange: (selected: string[]) => void;
  };

  let { items, selected, label, allLabel, noneLabel, search, empty, onchange }: CheckListPropsType =
    $props();

  const chosen = $derived(new Set(selected));
  // ! As ticked when the list opened: a row never moves under the pointer.
  const ticked = new Set(untrack(() => selected));
  const rows = $derived(
    tickedFirst(items, (item) => ticked.has(item.value)).map((item) => ({
      ...item,
      disabled: item.disabled ?? false,
    })),
  );
  const enabled = $derived(rows.filter((item) => !item.disabled));

  let query = $state("");

  const found = $derived.by(() => {
    const needle = normalizeSearch(query);

    return rows.filter(({ label, value }) =>
      [label, value].some((name) => matchesSearch(name, needle)),
    );
  });
  const offered = $derived(found.filter((item) => !item.disabled).map((item) => item.value));

  // ! « All » and « none » act on what the search finds: what is ticked outside it stays so.
  const outside = (): string[] => selected.filter((value) => !offered.includes(value));

  const toggle = (value: string, checked: boolean): void =>
    onchange(checked ? [...selected, value] : selected.filter((item) => item !== value));
</script>

{#if items.length === 0}
  <EmptyState text={empty} />
{:else}
  <div class="flex flex-col gap-3">
    {#if items.length > 1}
      <SearchField bind:value={query} busy={false} placeholder={search} aria-label={search} />
    {/if}
    <div class="flex flex-col overflow-hidden rounded-lg border">
      <div class="flex flex-wrap items-center justify-between gap-2 border-b bg-muted/50 px-3 py-2">
        <LiveText
          live={selectedCount(selected.length, enabled.length)}
          class="text-hint text-muted-foreground"
        />
        <div class="flex flex-wrap gap-1.5">
          <TextButton
            label={allLabel}
            icon={IconName.CHECK}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={offered.every((value) => chosen.has(value))}
            onclick={() => onchange([...outside(), ...offered])}
          />
          <TextButton
            label={noneLabel}
            icon={IconName.X}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={!offered.some((value) => chosen.has(value))}
            onclick={() => onchange(outside())}
          />
        </div>
      </div>
      <ul
        class={cn("m-0 flex list-none flex-col overflow-y-auto p-0", WINDOW_LIST_CLASSES)}
        {@attach edgeFade}
        aria-label={label}
      >
        {#each found as item (item.value)}
          <li class="shrink-0 border-b last:border-b-0">
            <!-- ! The checkbox already says it's selected: a checked row keeps only its hover tint,
          never a lit background too. -->
            <label
              class={cn(
                "flex items-center gap-3 px-3 py-2.5",
                ROW_SURFACE_CLASSES,
                item.disabled
                  ? "cursor-not-allowed opacity-60"
                  : ["cursor-pointer", ROW_HOVER_CLASSES],
              )}
            >
              <Checkbox
                checked={chosen.has(item.value)}
                disabled={item.disabled}
                onCheckedChange={(checked) => toggle(item.value, checked === true)}
              />
              {#if item.channel}
                <ChannelAvatar
                  url={item.image}
                  name={item.label}
                  size={AvatarSize.SM}
                  live={item.channel.live}
                />
              {:else}
                <Avatar url={item.image} name={item.label} size={AvatarSize.SM} />
              {/if}
              <div class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-2 gap-y-0.5">
                <span class="font-semibold">{item.label}</span>
                {#if item.hint}<span class="text-xs text-muted-foreground">
                    <RichText text={item.hint} />
                  </span>{/if}
              </div>
            </label>
          </li>
        {:else}
          <li class="px-3 py-6 text-center"><SearchNoResult shown={true} {query} /></li>
        {/each}
      </ul>
    </div>
  </div>
{/if}
