<script lang="ts">
  import { untrack } from "svelte";

  import { Input } from "$lib/components/ui/input";
  import { previewSummary, testSummary } from "../../lib/api/client";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import type { NotificationPreviewType } from "../../lib/bindings/NotificationPreviewType";
  import { NotificationTarget } from "../../lib/bindings/NotificationTarget";
  import type { NotificationTestRequestType } from "../../lib/bindings/NotificationTestRequestType";
  import type { NotificationTestType } from "../../lib/bindings/NotificationTestType";
  import { SummaryFormat } from "../../lib/bindings/SummaryFormat";
  import type { SummaryPreviewRequestType } from "../../lib/bindings/SummaryPreviewRequestType";
  import { SummaryStyle } from "../../lib/bindings/SummaryStyle";
  import { describeCode, isLogged, toApiError } from "../../lib/errors/errors.utils";
  import { Language } from "../../lib/i18n/i18n.constants";
  import { locale, t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { PREVIEW_DEBOUNCE_MS } from "../../lib/notifications/preview.constants";
  import { isServer, isTopic } from "../../lib/notifications/ntfy.utils";
  import { NTFY_NAME } from "../../lib/partners.constants";
  import { coreLimits } from "../../lib/state/limits";
  import { notificationAppLanguage } from "../../lib/state/preferences.svelte";
  import { strong } from "../../lib/text.utils";
  import {
    clockInputValueToMinutes,
    minutesToClockInputValue,
  } from "../../lib/time/quiet-window.utils";
  import { resolvedTimeZone } from "../../lib/time/time.svelte";
  import { tellNotificationTests } from "../settings/settings.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import FormField from "../ui/FormField.svelte";
  import Icon from "../ui/Icon.svelte";
  import Notice from "../ui/Notice.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Setting from "../ui/Setting.svelte";
  import SwitchedPart from "../ui/SwitchedPart.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { edgeFade } from "../ui/edge-fade.utils";
  import { PictureExemption } from "../ui/picture.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import DiscordPreview from "./DiscordPreview.svelte";
  import NtfyPreview from "./NtfyPreview.svelte";
  import SummaryVirtual from "./SummaryVirtual.svelte";
  import TelegramPreview from "./TelegramPreview.svelte";

  type DailySummaryPropsType = { draft: GlobalSettingsType };

  let { draft = $bindable() }: DailySummaryPropsType = $props();

  const PREVIEW_PANEL = "summary-preview";

  let target = $state<NotificationTarget>(
    untrack(() => {
      const { discord, telegram, ntfy } = draft.notifications;

      if (discord.enabled || (!telegram.enabled && !ntfy.enabled)) {
        return NotificationTarget.DISCORD;
      }

      return telegram.enabled ? NotificationTarget.TELEGRAM : NotificationTarget.NTFY;
    }),
  );
  let preview = $state<NotificationPreviewType | null>(null);
  let failure = $state<ErrorApiMessage | null>(null);
  let timeError = $state<string | undefined>();
  let testing = $state(false);
  let opened = $state<string | null>(null);
  let asked = 0;

  const limits = $derived(coreLimits());
  const summary = $derived(draft.notifications.summary);
  const zone = $derived(resolvedTimeZone(draft.time_zone));

  // ! In the language the summary goes out in, `AUTO` included: the miner resolves it as it sends.
  const request = $derived<SummaryPreviewRequestType>({
    format: summary.format,
    style: summary.style,
    language:
      draft.notifications.language === Language.AUTO
        ? notificationAppLanguage(draft)
        : draft.notifications.language,
    time_zone: zone,
    per_account: summary.per_account,
    virtual_bets: summary.virtual_bets,
    virtual_picks: summary.virtual_picks,
  });

  const targets = $derived.by((): NotificationTestRequestType[] => {
    const { discord, telegram, ntfy, webhook } = draft.notifications;
    const topic = ntfy.topic.trim();

    return [
      ...(discord.enabled && discord.webhook_url.trim()
        ? [
            {
              target: NotificationTarget.DISCORD,
              webhook_url: discord.webhook_url,
              identity: discord.identity,
            } as const,
          ]
        : []),
      ...(telegram.enabled && telegram.bot_token.trim() && telegram.chat_id.trim()
        ? [
            {
              target: NotificationTarget.TELEGRAM,
              bot_token: telegram.bot_token,
              chat_id: telegram.chat_id,
            } as const,
          ]
        : []),
      ...(ntfy.enabled && isTopic(topic, limits.ntfy_topic_max_chars) && isServer(ntfy.server)
        ? [
            {
              target: NotificationTarget.NTFY,
              server: ntfy.server,
              topic,
              token: ntfy.token,
              allow_local: ntfy.allow_local,
            } as const,
          ]
        : []),
      ...(webhook.enabled && webhook.url.trim()
        ? [
            {
              target: NotificationTarget.WEBHOOK,
              url: webhook.url,
              authorization: webhook.authorization,
              allow_local: webhook.allow_local,
            } as const,
          ]
        : []),
    ];
  });

  const reachesNobody = $derived(
    summary.enabled &&
      targets.length === 0 &&
      !draft.notifications.system &&
      !draft.notifications.browser,
  );

  // ! Read as text: a draft given again unchanged asks the miner nothing.
  const wanted = $derived(JSON.stringify(request));

  $effect(() => {
    const asking = JSON.parse(wanted) as SummaryPreviewRequestType;
    const ask = ++asked;
    const timer = setTimeout(async () => {
      try {
        const answer = await previewSummary(asking);

        if (ask === asked) {
          preview = answer;
          failure = null;
        }
      } catch (e: unknown) {
        if (ask === asked) {
          failure = toApiError(e).code;
        }
      }
    }, PREVIEW_DEBOUNCE_MS);

    return () => clearTimeout(timer);
  });

  const setTime = (raw: string): void => {
    const minutes = clockInputValueToMinutes(raw);

    timeError = minutes === null ? t.quiet_window_time_required() : undefined;

    if (minutes !== null) {
      draft.notifications.summary.minutes = minutes;
    }
  };

  const sendTest = async (): Promise<void> => {
    testing = true;

    // ! Each target apart: one refused at once hides nothing of those that were reached.
    const results = await Promise.all(
      targets.map(async (to): Promise<NotificationTestType> => {
        try {
          return await testSummary({ summary: request, target: to });
        } catch (e: unknown) {
          return { target: NotificationTarget[to.target], problem: toApiError(e).code };
        }
      }),
    );

    testing = false;
    tellNotificationTests(results);
  };
</script>

{#snippet lead()}<span class="text-muted-foreground">
    <Icon name={IconName.CHART} size={16} />
  </span>{/snippet}

<section class="flex min-w-0 flex-col rounded-lg border px-3" data-daily-summary>
  <Setting
    title={t.summary_title()}
    description={t.summary_hint()}
    {lead}
    checked={summary.enabled}
    disabled={false}
    onchange={(enabled) => (draft.notifications.summary.enabled = enabled)}
  />
  <SwitchedPart
    on={summary.enabled}
    class="grid gap-x-8 gap-y-5 border-t py-3 @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]"
  >
    <div class="flex min-w-0 flex-col gap-4">
      <FormField
        id="summary-time"
        label={t.summary_time()}
        hint={t.quiet_window_zone_hint({ zone: strong(zone) })}
        error={timeError}
      >
        <Input
          id="summary-time"
          type="time"
          value={minutesToClockInputValue(summary.minutes)}
          oninput={(event) => setTime(event.currentTarget.value)}
        />
      </FormField>
      <FormField
        id="summary-format"
        label={t.summary_format()}
        hint={summary.format === SummaryFormat.PICTURE ? t.summary_text_only() : undefined}
      >
        <Segmented
          value={summary.format}
          label={t.summary_format()}
          options={[
            { value: SummaryFormat.PICTURE, label: t.summary_format_picture() },
            { value: SummaryFormat.TEXT, label: t.summary_format_text() },
          ]}
          onchange={(format) => (draft.notifications.summary.format = format)}
        />
      </FormField>
      {#if summary.format === SummaryFormat.PICTURE}
        <FormField id="summary-style" label={t.summary_style()}>
          <Segmented
            value={summary.style}
            label={t.summary_style()}
            options={[
              { value: SummaryStyle.APP, label: t.summary_style_app() },
              { value: SummaryStyle.STRIP, label: t.summary_style_strip() },
            ]}
            onchange={(style) => (draft.notifications.summary.style = style)}
          />
        </FormField>
      {/if}
      <div class="flex flex-col border-t">
        <Setting
          title={t.summary_per_account()}
          description={t.summary_per_account_hint()}
          checked={summary.per_account}
          disabled={false}
          onchange={(on) => (draft.notifications.summary.per_account = on)}
        />
        <Setting
          title={t.summary_virtual_title()}
          description={t.summary_virtual_hint()}
          checked={summary.virtual_bets}
          disabled={false}
          onchange={(on) => (draft.notifications.summary.virtual_bets = on)}
        />
        <SwitchedPart on={summary.virtual_bets}>
          <SummaryVirtual
            picks={summary.virtual_picks}
            onchange={(picks) => (draft.notifications.summary.virtual_picks = picks)}
          />
        </SwitchedPart>
      </div>
      {#if reachesNobody}
        <Notice tone={NoticeTone.WARNING} text={t.summary_no_target()} />
      {/if}
      <div>
        <ActionButton
          icon={IconName.BELL}
          label={t.summary_send_test()}
          busyLabel={t.common_testing()}
          busy={testing}
          disabled={targets.length === 0}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          onclick={() => void sendTest()}
        />
      </div>
    </div>
    <div class="flex min-w-0 flex-col gap-3">
      <Segmented
        value={target}
        label={t.notify_preview()}
        panel={PREVIEW_PANEL}
        options={[
          {
            value: NotificationTarget.DISCORD,
            label: t.settings_discord(),
            icon: IconName.DISCORD,
          },
          {
            value: NotificationTarget.TELEGRAM,
            label: t.settings_telegram(),
            icon: IconName.TELEGRAM,
          },
          { value: NotificationTarget.NTFY, label: NTFY_NAME, icon: IconName.NTFY },
        ]}
        onchange={(next) => (target = next)}
      />
      <div id={PREVIEW_PANEL} role="tabpanel" tabindex="0" aria-label={t.notify_preview()}>
        {#if failure}
          {#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}
          <Notice
            tone={NoticeTone.WARNING}
            text={t.notify_preview_failed({ error: describeCode(failure) })}
            after={isLogged(failure) ? logs : undefined}
          />
        {:else if preview && target === NotificationTarget.TELEGRAM}
          <TelegramPreview {preview} locale={locale.current} onpicture={(src) => (opened = src)} />
        {:else if preview && target === NotificationTarget.NTFY}
          <NtfyPreview {preview} locale={locale.current} />
        {:else if preview}
          <DiscordPreview {preview} locale={locale.current} onpicture={(src) => (opened = src)} />
        {/if}
      </div>
    </div>
  </SwitchedPart>
</section>

<!-- ! Never narrower than what its smallest words need: on a phone it scrolls sideways. -->
<Dialog
  open={opened !== null}
  title={t.notify_preview_picture()}
  wide={true}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={() => (opened = null)}
>
  <div class="overflow-x-auto" {@attach edgeFade}>
    <img
      data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
      class="mx-auto block w-full min-w-[600px] rounded-lg"
      src={opened}
      alt=""
    />
  </div>
</Dialog>
