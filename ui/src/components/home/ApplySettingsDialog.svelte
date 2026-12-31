<script lang="ts">
  import {
    copySettings,
    EVERY_SETTING,
    nothingCopied,
    ownChannelsLeftOut,
    settingsTaken,
    type SettingsCopyType,
  } from "../../lib/accounts/settings-copy";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { accountPerson, strong } from "../../lib/text.utils";
  import OwnChannelLeftOut from "../account/OwnChannelLeftOut.svelte";
  import StrategiesLost from "../account/StrategiesLost.svelte";
  import SettingsCopyFields from "../account/settings/SettingsCopyFields.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! One account's Drops and channel points settings copied onto the accounts chosen on the
  // Home, as an account's own settings do for one (`AccountCopySection`).
  type ApplySettingsDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: ApplySettingsDialogPropsType = $props();

  const all = $derived(app.snapshot?.accounts ?? []);
  let sourceId = $state<string | null>(null);
  const source = $derived(
    all.find((a) => a.id === sourceId) ??
      all.find((a) => !accounts.some((chosen) => chosen.id === a.id)) ??
      all[0] ??
      null,
  );
  const targets = $derived(accounts.filter((a) => a.id !== source?.id));
  let parts = $state<SettingsCopyType>(EVERY_SETTING);

  const close = (): void => {
    sourceId = null;
    parts = EVERY_SETTING;
    onclose();
  };

  const changes = $derived(source ? [settingsTaken(source, parts)] : []);

  let applying = $state(false);

  const apply = async (): Promise<void> => {
    if (!source) {
      return;
    }

    applying = true;

    const copied = await copySettings(source, targets, parts);

    applying = false;

    if (copied) {
      close();
    }
  };
</script>

<Dialog
  {open}
  title={t.home_apply_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={applying}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-4">
    <SettingsCopyFields
      id="apply-from"
      accounts={all}
      {source}
      bind:parts
      onsource={(id) => (sourceId = id)}
    />
    <p class="text-hint text-muted-foreground">
      {#if targets.length > 0}
        <RichText
          text={t.home_apply_hint({ account: peopleMarkers(0, targets.length) })}
          people={targets.map(accountPerson)}
        />
      {:else}
        {t.home_apply_no_target()}
      {/if}
    </p>
    {#if source}<OwnChannelLeftOut accounts={ownChannelsLeftOut(source, targets, parts)} />{/if}
    <StrategiesLost targets={targets.map((account) => ({ account, changes }))} />
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={close}
    />
    <ActionButton
      label={t.bulk_apply({ changeCount: strong(targets.length) })}
      widest={[t.bulk_apply({ changeCount: strong(all.length) })]}
      icon={IconName.COPY}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      busyLabel=""
      busy={applying}
      disabled={!source || targets.length === 0 || nothingCopied(parts)}
      onclick={apply}
    />
  {/snippet}
</Dialog>
