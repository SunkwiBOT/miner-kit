<script lang="ts" generics="T extends string">
  import { Button } from "$lib/components/ui/button";
  import {
    Command,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
    CommandSeparator,
  } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { escapeEmphasis } from "../../lib/text.utils";
  import { overlay } from "../../lib/state/overlay.svelte";
  import Avatar from "./Avatar.svelte";
  import AvatarStack from "./AvatarStack.svelte";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import { AvatarSize } from "./picture.constants";
  import { BUTTON_VARIANTS, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import {
    MENU_EDGE_GAP,
    MENU_FIT_WIDTH_CLASSES,
    MULTI_ALL_VALUE,
    MULTI_CHECKED_OPTION,
    MULTI_ITEM_CLASSES,
    MULTI_PICTURES_MAX,
    MenuAlign,
    SEARCH_FROM,
    SELECT_SUMMARY_CLASSES,
    SELECT_TRIGGER_CLASSES,
  } from "./menu.constants";
  import { tickedFirst } from "./selection.utils";
  import { centerOption, matchOption } from "./ui.utils";

  type OptionType = {
    value: T;
    label: string;
    description?: string;
    // ! Set, even to nothing, for an option that is an account or a channel: its initials then stand
    // for the picture it lacks.
    image?: string | undefined;
    // ! What else a search finds it by, beside its label (an account's own name under its nickname).
    names?: string[];
    icon?: IconName;
    // ! The channels it is about, at the end of its row: the first ones pictured, the others counted.
    people?: { key: string; url: string | undefined; name: string }[];
    group?: string;
  };

  type MultiSelectPropsType = {
    values: T[];
    options: OptionType[];
    label: string;
    allLabel: string;
    noneLabel: string;
    countLabel: (count: number) => string;
    align: MenuAlign;
    // ! An entity picker (channels, accounts, games, campaigns, Steam accounts) always shows its
    // search field; left unset, a fixed option set only shows it from SEARCH_FROM options.
    searchable?: boolean;
    // ! At most that many: past it, the others are off and say why (`hint`), and no row ticks all.
    limit?: { maximum: number; hint: string };
    onchange: (values: T[]) => void;
  };

  let {
    values,
    options,
    label,
    allLabel,
    noneLabel,
    countLabel,
    align,
    searchable,
    limit,
    onchange,
  }: MultiSelectPropsType = $props();

  const showSearch = $derived(searchable ?? options.length >= SEARCH_FROM);

  const uid = $props.id();
  // ! The search field names the list it filters: the command primitive only does so for a viewport.
  const listId = `${uid}-list`;

  let open = $state(false);

  let list = $state<HTMLElement | null>(null);

  $effect(() => {
    if (list) {
      return centerOption(list, MULTI_CHECKED_OPTION);
    }
  });

  const all = $derived(values.length === options.length);

  const full = $derived(limit !== undefined && values.length >= limit.maximum);
  const tooMany = $derived(limit !== undefined && options.length > limit.maximum);

  const some = $derived(values.length > 0);

  // ! Set as the list opens: toggling options afterwards keeps the highlight in place.
  let highlighted = $state("");

  const highlightFirstChecked = (opening: boolean): void => {
    if (opening) {
      ticked = new Set(values);
      highlighted = all
        ? MULTI_ALL_VALUE
        : (groups.flatMap((group) => group.options).find((option) => ticked.has(option.value))
            ?.value ?? "");
    }
  };

  const summary = $derived.by(() => {
    if (values.length === 0) {
      return noneLabel;
    }

    if (all) {
      return allLabel;
    }

    const only = options.find((option) => option.value === values[0]);

    return values.length === 1 && only ? escapeEmphasis(only.label) : countLabel(values.length);
  });

  const pictures = $derived(
    options
      .filter((option) => "image" in option && values.includes(option.value))
      .slice(0, MULTI_PICTURES_MAX),
  );

  // ! As ticked when the list opened: a row never moves under the pointer.
  let ticked = $state.raw<ReadonlySet<string>>(new Set());

  const byGroup = $derived(
    options.reduce<{ heading?: string; options: OptionType[] }[]>((list, option) => {
      const last = list.at(-1);

      if (last && last.heading === option.group) {
        last.options.push(option);
      } else {
        list.push({ heading: option.group, options: [option] });
      }

      return list;
    }, []),
  );

  const groups = $derived(
    tickedFirst(
      byGroup.map((group) => ({
        ...group,
        options: tickedFirst(group.options, (option) => ticked.has(option.value)),
      })),
      (group) => group.options.some((option) => ticked.has(option.value)),
    ),
  );

  const toggle = (value: T): void => {
    onchange(values.includes(value) ? values.filter((item) => item !== value) : [...values, value]);
  };

  const toggleAll = (): void => {
    onchange(all ? [] : options.map((option) => option.value));
  };
</script>

{#snippet box(on: boolean, some: boolean)}
  <span
    class={cn(
      "flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input in-data-selected:border-accent-foreground/50",
      (on || some) && "border-primary bg-primary text-primary-foreground",
    )}
    aria-hidden="true"
  >
    <!-- ! The `size-` class keeps the command item's own svg sizing off this smaller mark. -->
    {#if on}<Icon name={IconName.CHECK} size={12} class="size-3" />{:else if some}<Icon
        name={IconName.MINUS}
        size={12}
        class="size-3"
      />{/if}
  </span>
{/snippet}

{#snippet item(option: OptionType)}
  {@const on = values.includes(option.value)}
  {@const off = full && !on}
  {@const description = off ? limit?.hint : option.description}
  <CommandItem
    value={option.value}
    keywords={[option.label, option.description ?? "", ...(option.names ?? [])]}
    aria-checked={on}
    disabled={off}
    class={MULTI_ITEM_CLASSES}
    onSelect={() => toggle(option.value)}
  >
    {@render box(on, false)}
    {#if "image" in option}
      <Avatar url={option.image} name={option.label} size={AvatarSize.XS} />
    {:else if option.icon}
      <Icon name={option.icon} size={14} />
    {/if}
    <!-- ! Never cut: an option's name and its description wrap, its numbers bold. -->
    {#if description}
      <span class="flex min-w-0 flex-col">
        <span class="min-w-0 [overflow-wrap:anywhere]">{option.label}</span>
        <!-- ! On a highlighted or checked option's fill, the grey would lose its contrast: the option's own colour. -->
        <span
          class="min-w-0 text-hint text-muted-foreground [overflow-wrap:anywhere] in-aria-checked:text-selected-foreground in-data-selected:text-accent-foreground"
        >
          <RichText text={description} plain={true} />
        </span>
      </span>
    {:else}
      <span class="min-w-0 [overflow-wrap:anywhere]">{option.label}</span>
    {/if}
    {#if option.people?.length}
      <span class="ml-auto flex shrink-0 items-center gap-1.5 pl-2">
        <AvatarStack people={option.people.slice(0, MULTI_PICTURES_MAX)} size={AvatarSize.XS} />
        {#if option.people.length > MULTI_PICTURES_MAX}
          <span class="text-hint tabular-nums">
            +{number(option.people.length - MULTI_PICTURES_MAX)}
          </span>
        {/if}
      </span>
    {/if}
  </CommandItem>
{/snippet}

<Popover bind:open onOpenChange={highlightFirstChecked}>
  <PopoverTrigger>
    {#snippet child({ props })}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
        role="combobox"
        aria-expanded={open}
        aria-label={label}
        class={SELECT_TRIGGER_CLASSES}
      >
        <span class="flex min-w-0 items-center gap-2">
          {#if pictures.length}
            <AvatarStack
              people={pictures.map((option) => ({
                key: option.value,
                url: option.image,
                name: option.label,
              }))}
              size={AvatarSize.XS}
            />
          {/if}
          <span class={SELECT_SUMMARY_CLASSES}><RichText text={summary} plain={true} /></span>
        </span>
        <Icon name={IconName.CHEVRONS_UP_DOWN} size={16} class="opacity-50" />
      </Button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class={MENU_FIT_WIDTH_CLASSES}
    align={align === MenuAlign.RIGHT ? "end" : "start"}
    collisionPadding={{
      top: MENU_EDGE_GAP,
      right: MENU_EDGE_GAP,
      left: MENU_EDGE_GAP,
      bottom: overlay.bottom + MENU_EDGE_GAP,
    }}
  >
    <!-- ! The list takes the popover's room, the screen's available height minus the search field. -->
    <Command
      class="min-h-0"
      bind:value={highlighted}
      filter={matchOption}
      label={t.select_search()}
      disableInitialScroll={true}
    >
      {#if showSearch}
        <CommandInput placeholder={t.select_search()} aria-controls={listId} />
      {/if}
      <CommandList
        id={listId}
        bind:ref={list}
        class="max-h-none min-h-0 flex-1 p-1"
        aria-label={label}
      >
        <CommandEmpty>{t.select_empty()}</CommandEmpty>
        {#if !tooMany}<CommandItem
            value={MULTI_ALL_VALUE}
            keywords={[allLabel]}
            aria-checked={all ? true : some ? "mixed" : false}
            class={MULTI_ITEM_CLASSES}
            onSelect={toggleAll}
          >
            {@render box(all, some)}
            <span class="min-w-0 [overflow-wrap:anywhere]">{allLabel}</span>
          </CommandItem>
          <CommandSeparator class="my-1" />{/if}
        {#each groups as group, index (index)}
          {#if group.heading}
            <CommandGroup heading={group.heading} class="p-0">
              {#each group.options as option (option.value)}
                {@render item(option)}
              {/each}
            </CommandGroup>
          {:else}
            {#each group.options as option (option.value)}
              {@render item(option)}
            {/each}
          {/if}
        {/each}
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>
