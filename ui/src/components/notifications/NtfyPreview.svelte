<script lang="ts">
  import type { NotificationPreviewType } from "../../lib/bindings/NotificationPreviewType";
  import { IconName } from "../../lib/icons.constants";
  import { previewImage } from "../../lib/notifications/preview.utils";
  import { PREVIEW_AVATAR_URL } from "../../lib/notifications/preview.constants";
  import { NTFY_NAME } from "../../lib/partners.constants";
  import Icon from "../ui/Icon.svelte";
  import { PictureExemption } from "../ui/picture.constants";
  import { previewTime } from "./notifications.utils";

  type NtfyPreviewPropsType = { preview: NotificationPreviewType; locale: string };

  let { preview, locale }: NtfyPreviewPropsType = $props();

  const picture = $derived(previewImage(preview.ntfy.attach));
</script>

<!-- ! Drawn like a phone's own notification, opened: the app and the time, the title and the text,
the app's logo on their right, the picture under them. -->
<div
  data-brand-exempt
  class="rounded-lg bg-[#101312] p-3 [font-family:Roboto,-apple-system,'Segoe_UI',Helvetica,Arial,sans-serif] text-[#e1e3e1]"
>
  <div class="w-full max-w-[420px] rounded-2xl bg-[#1f2523] p-4">
    <div class="flex items-start gap-3">
      <div class="flex min-w-0 flex-1 flex-col gap-1">
        <div class="flex items-center gap-1.5 text-xs text-[#a9b4b0]">
          <span class="text-brand-ntfy"><Icon name={IconName.NTFY} size={14} /></span>
          {NTFY_NAME}
          <time>{previewTime(locale, undefined)}</time>
        </div>
        <div class="text-[0.9375rem] font-medium break-words">{preview.ntfy.title}</div>
        <div class="text-sm leading-[1.35] break-words whitespace-pre-wrap">
          {preview.ntfy.text}
        </div>
      </div>
      <img
        data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
        class="size-10 shrink-0 rounded-full"
        src={PREVIEW_AVATAR_URL}
        alt=""
      />
    </div>
    {#if picture}<img
        data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
        class="mt-3 block max-h-64 rounded-xl object-contain"
        src={picture}
        alt=""
      />{/if}
  </div>
</div>
