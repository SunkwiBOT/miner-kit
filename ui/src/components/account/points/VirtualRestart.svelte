<script lang="ts" module>
  import type { VirtualStrategyType } from "../../../lib/bindings/VirtualStrategyType";

  export type VirtualTargetType = { login: string; strategy: VirtualStrategyType };
</script>

<script lang="ts">
  import { CommandName } from "../../../lib/bindings/CommandName";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { run } from "../../../lib/state/session";
  import { strong } from "../../../lib/text.utils";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import { ButtonVariant } from "../../ui/button.constants";

  // ! Asked before a virtual strategy starts again from its first balance: it acts at once.
  type VirtualRestartPropsType = {
    accountId: string;
    target: VirtualTargetType | null;
    // ! `done`: it started again, else the question was closed.
    onclose: (done: boolean) => void;
  };

  let { accountId, target, onclose }: VirtualRestartPropsType = $props();

  let busy = $state(false);

  const restart = async (): Promise<void> => {
    if (!target) {
      return;
    }

    busy = true;

    if (
      await run({
        command: CommandName.RESTART_VIRTUAL_STRATEGY,
        account_id: accountId,
        login: target.login,
        strategy_id: target.strategy.id,
      })
    ) {
      onclose(true);
    }

    busy = false;
  };
</script>

<ConfirmDialog
  open={target !== null}
  title={t.virtual_restart_title()}
  text={t.virtual_restart_text({ name: strong(target?.strategy.name ?? "") })}
  confirmLabel={t.virtual_restart()}
  busyLabel={t.virtual_restarting()}
  confirmIcon={IconName.UNDO}
  confirmVariant={ButtonVariant.PRIMARY}
  {busy}
  onconfirm={() => void restart()}
  oncancel={() => onclose(false)}
/>
