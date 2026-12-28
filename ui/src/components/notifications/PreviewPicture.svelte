<script lang="ts">
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { PictureExemption } from "../ui/picture.constants";

  // ! `onopen`: a picture with words to read, too small here, opens full size.
  type PreviewPicturePropsType = {
    src: string;
    class: string;
    onopen: ((src: string) => void) | undefined;
  };

  let { src, class: className, onopen }: PreviewPicturePropsType = $props();
</script>

{#if onopen}
  <button
    type="button"
    class={cn(
      "block cursor-pointer outline-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring focus-visible:outline-solid",
      className,
    )}
    aria-label={t.notify_preview_picture()}
    onclick={() => onopen(src)}
  >
    <img
      data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
      class="block w-full rounded-[inherit]"
      {src}
      alt=""
    />
  </button>
{:else}
  <img data-picture-exempt={PictureExemption.MESSAGE_PREVIEW} class={className} {src} alt="" />
{/if}
