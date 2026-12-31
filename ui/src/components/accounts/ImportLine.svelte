<script lang="ts">
  import { cn } from "$lib/utils";
  import { ImportLineStatus } from "../../lib/accounts/token-import.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import AvatarImage from "../ui/AvatarImage.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { badgeClasses } from "../ui/badge.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { PictureKind } from "../ui/picture.constants";

  // ! One account an import brings, from a pasted token or a file: where it stands, and under it what
  // the user should know.
  type ImportLinePropsType = {
    status: ImportLineStatus;
    name: string;
    // ! `null`: not known yet, no picture stands for it.
    picture: { url: string | undefined } | null;
    label: string;
    note: string | null;
    onremove: (() => void) | undefined;
    action?: { label: string; icon: IconName; run: () => void };
  };

  let { status, name, picture, label, note, onremove, action }: ImportLinePropsType = $props();

  const STATUS_CLASSES: Record<ImportLineStatus, string> = {
    [ImportLineStatus.PENDING]: "border-dashed border-input text-muted-foreground",
    [ImportLineStatus.CHECKING]: "border-dashed border-input text-muted-foreground",
    [ImportLineStatus.VALID]: badgeClasses(BadgeMeaning.DONE),
    [ImportLineStatus.ALREADY_ADDED]: badgeClasses(BadgeMeaning.OFF),
    [ImportLineStatus.REFRESHED]: badgeClasses(BadgeMeaning.DONE),
    [ImportLineStatus.SIGN_IN_AGAIN]: badgeClasses(BadgeMeaning.ATTENTION),
    [ImportLineStatus.DUPLICATE]: badgeClasses(BadgeMeaning.ATTENTION),
    [ImportLineStatus.INVALID]: badgeClasses(BadgeMeaning.ERROR),
    [ImportLineStatus.OTHER_ERROR]: badgeClasses(BadgeMeaning.ERROR),
    [ImportLineStatus.NOT_IMPORTED]: badgeClasses(BadgeMeaning.OFF),
  };

  const STATUS_ICONS: Record<Exclude<ImportLineStatus, ImportLineStatus.CHECKING>, IconName> = {
    [ImportLineStatus.PENDING]: IconName.X,
    [ImportLineStatus.VALID]: IconName.CHECK,
    [ImportLineStatus.ALREADY_ADDED]: IconName.CHECK,
    [ImportLineStatus.REFRESHED]: IconName.CHECK,
    [ImportLineStatus.SIGN_IN_AGAIN]: IconName.ALERT,
    [ImportLineStatus.DUPLICATE]: IconName.COPY,
    [ImportLineStatus.INVALID]: IconName.X,
    [ImportLineStatus.OTHER_ERROR]: IconName.X,
    [ImportLineStatus.NOT_IMPORTED]: IconName.MINUS,
  };
</script>

<li
  class={cn(
    "flex shrink-0 flex-col gap-1 rounded-md border px-2 py-1.5 text-hint",
    STATUS_CLASSES[status],
  )}
  data-import-line={status}
>
  <div class="flex items-center gap-2">
    {#if status === ImportLineStatus.CHECKING}
      <Spinner size={14} />
    {:else}
      <Icon name={STATUS_ICONS[status]} size={14} />
    {/if}
    {#if picture}
      <AvatarImage
        url={picture.url}
        {name}
        kind={PictureKind.PERSON}
        class="size-5.5 text-initial-sm"
      />
    {/if}
    <span class="min-w-0 flex-1 truncate font-medium">{name}</span>
    <span class="min-w-0 shrink truncate text-muted-foreground">{label}</span>
    {#if onremove}
      <!-- ! It takes the line out of this import, never deletes an account: « Remove <line> ». -->
      <IconButton
        icon={IconName.X}
        label={`${t.confirm_remove()} ${name}`.trim()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.DANGER_GHOST}
        size={ButtonSize.SM}
        onclick={onremove}
      />
    {/if}
  </div>
  {#if note}
    <p class="flex items-start gap-1.5 pl-[22px] text-muted-foreground">
      <Icon name={IconName.ALERT} size={12} class="mt-0.5" />
      <span class="min-w-0"><RichText text={note} /></span>
    </p>
  {/if}
  {#if action}
    <span class="pl-[22px]">
      <TextButton
        label={action.label}
        icon={action.icon}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={action.run}
      />
    </span>
  {/if}
</li>
