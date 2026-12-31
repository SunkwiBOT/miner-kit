<script lang="ts">
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import { accountChannel, ensureChannels, isLive } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { AccountSettingRow } from "../../lib/state/routes.constants";
  import FormField from "../ui/FormField.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import ChannelChips from "./points/ChannelChips.svelte";
  import ChannelsDialog from "./points/ChannelsDialog.svelte";

  // ! The channels of the account's list whose predictions are not recorded, all the others being so.
  type PredictionExceptionsPropsType = {
    account: AccountSnapshotType;
    settings: AccountSettingsType;
    onchange: (apply: (settings: AccountSettingsType) => void) => void;
  };

  let { account, settings, onchange }: PredictionExceptionsPropsType = $props();

  const streamers = $derived(settings.channel_points.streamers);
  const out = $derived(
    streamers.filter((streamer) => !streamer.record_predictions).map(({ login }) => login),
  );
  const channelOf = (login: string): ChannelType | undefined => accountChannel(account, login);

  let choosing = $state(false);

  $effect(() => {
    ensureChannels(out.filter((login) => !channelOf(login)));
  });

  const leaveOut = (logins: string[]): void => {
    const left = new Set(logins);

    onchange((next) => {
      for (const streamer of next.channel_points.streamers) {
        streamer.record_predictions = !left.has(streamer.login);
      }
    });
  };
</script>

<div class="pt-1" data-setting-row={AccountSettingRow.PREDICTION_EXCEPT} data-spotlight-item>
  <FormField id="record-except" label={t.record_except_title()} hint={t.record_except_hint()}>
    <ChannelChips
      logins={out}
      {channelOf}
      title={t.record_except_title()}
      onremove={(login) => leaveOut(out.filter((one) => one !== login))}
      onmore={() => (choosing = true)}
    >
      <TextButton
        label={t.channel_points_add_title()}
        icon={IconName.PLUS}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={streamers.length === 0}
        onclick={() => (choosing = true)}
      />
    </ChannelChips>
  </FormField>
</div>

<ChannelsDialog
  open={choosing}
  title={t.record_except_title()}
  text={t.record_except_hint()}
  items={streamers.map(({ login }) => ({
    value: login,
    label: channelOf(login)?.display_name ?? login,
    image: channelOf(login)?.avatar_url,
    hint: "",
    channel: { live: isLive(login) },
  }))}
  chosen={out}
  onsave={leaveOut}
  onclose={() => (choosing = false)}
/>
