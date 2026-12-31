<script lang="ts">
  import { CommandName } from "../../../lib/bindings/CommandName";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { bettingStoppedText } from "../../../lib/points/points.utils";
  import { run } from "../../../lib/state/session";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { toast } from "../../../lib/state/toasts";
  import { personMarker, type TextPersonType } from "../../../lib/text.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import Notice from "../../ui/Notice.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { NoticeTone } from "../../ui/ui.constants";

  type BettingStoppedPropsType = {
    accountId: string;
    login: string;
    lost: number;
    limit: number | null;
    // ! Named where the notice does not stand under its channel.
    channel?: TextPersonType;
  };

  let { accountId, login, lost, limit, channel }: BettingStoppedPropsType = $props();

  let busy = $state(false);

  const resume = async (): Promise<void> => {
    busy = true;

    if (await run({ command: CommandName.RESUME_BETTING, account_id: accountId, login })) {
      toast(ToastKind.SUCCESS, t.betting_resume_done());
    }

    busy = false;
  };
</script>

<div data-betting-stopped>
  <Notice
    tone={NoticeTone.WARNING}
    title={t.event_kind_betting_stopped()}
    text={channel
      ? `${t.common_label({ label: personMarker(0) })} ${bettingStoppedText(login, lost, limit)}`
      : bettingStoppedText(login, lost, limit)}
    people={channel ? [channel] : undefined}
  >
    {#snippet actions()}
      <ActionButton
        icon={IconName.PLAY}
        label={t.betting_resume()}
        busyLabel={t.betting_resuming()}
        {busy}
        disabled={false}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        onclick={() => void resume()}
      />
    {/snippet}
  </Notice>
</div>
