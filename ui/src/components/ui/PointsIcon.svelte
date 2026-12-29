<script lang="ts">
  import { cn } from "$lib/utils";
  import { IconName } from "../../lib/icons.constants";
  import { pointsLook } from "../../platform/points-look.svelte";
  import Icon from "./Icon.svelte";
  import { INLINE_PICTURE_HEIGHT_CLASSES, PictureExemption } from "./picture.constants";
  import { POINTS_ICON_CLASSES } from "./ui.constants";

  // ! The icon of a channel's points, as tall as an inline picture: the channel's own where it chose
  // one, the platform's otherwise and while that picture does not load. The channel's own name for
  // its points names it, unless `named` says it is written beside; without one, the words around it do.
  type PointsIconPropsType = { login: string | undefined; named?: boolean };

  let { login, named = false }: PointsIconPropsType = $props();

  const look = $derived(login ? pointsLook(login) : undefined);

  const label = $derived(named ? undefined : look?.name);

  let broken = $state<string | null>(null);
</script>

{#if look?.icon_url && look.icon_url !== broken}
  {@const url = look.icon_url}
  <img
    class={cn(INLINE_PICTURE_HEIGHT_CLASSES, "aspect-square w-auto shrink-0 object-contain")}
    data-picture-exempt={PictureExemption.BARE}
    data-points-icon="own"
    src={url}
    alt={label ?? ""}
    loading="lazy"
    draggable="false"
    onerror={() => (broken = url)}
  />
{:else}
  <span
    class="inline-flex shrink-0"
    role={label ? "img" : undefined}
    aria-label={label}
    data-points-icon="platform"
  >
    <Icon name={IconName.CHANNEL_POINTS} size={16} class={POINTS_ICON_CLASSES} />
  </span>
{/if}
