<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import AvatarDialog from "./AvatarDialog.svelte";
  import IconButton from "./IconButton.svelte";
  import { ButtonSize, ButtonVariant } from "./button.constants";

  type AvatarButtonPropsType = { account: AccountSnapshotType };

  let { account }: AvatarButtonPropsType = $props();

  let choosing = $state(false);
</script>

<IconButton
  icon={IconName.IMAGE}
  label={t.avatar_edit()}
  busy={false}
  disabled={false}
  variant={ButtonVariant.GHOST}
  size={ButtonSize.SM}
  popup={true}
  onclick={() => (choosing = true)}
/>
<AvatarDialog open={choosing} {account} onclose={() => (choosing = false)} />
