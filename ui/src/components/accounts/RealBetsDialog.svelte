<script lang="ts">
  import { listAll } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { answerRealBets, realBets } from "../../lib/state/real-bets.svelte";
  import { accountPerson, personMarker, strong } from "../../lib/text.utils";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonVariant } from "../ui/button.constants";

  const bets = $derived(realBets.asked?.bets ?? []);
</script>

<ConfirmDialog
  open={realBets.asked !== null}
  title={t.bets_real_title()}
  text={t.streamer_predictions_warning()}
  confirmLabel={t.bets_real_confirm()}
  busyLabel={t.bets_real_confirm()}
  confirmIcon={IconName.CHECK}
  confirmVariant={ButtonVariant.PRIMARY}
  busy={false}
  onconfirm={() => answerRealBets(true)}
  oncancel={() => answerRealBets(false)}
>
  {#snippet extra()}
    <div class="mt-3 flex flex-col gap-2 text-hint" data-real-bets>
      <span class="font-medium text-foreground">{t.bets_real_accounts()}</span>
      <ul class="m-0 flex list-none flex-col gap-1.5 p-0 text-muted-foreground">
        {#each bets as { account, strategies } (account.id)}
          <li>
            <RichText
              text={`${t.common_label({ label: personMarker(0) })} ${listAll(strategies.map(strong))}`}
              people={[accountPerson(account)]}
            />
          </li>
        {/each}
      </ul>
    </div>
  {/snippet}
</ConfirmDialog>
