<script lang="ts">
  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { AccountState } from "../../lib/bindings/AccountState";
  import { accountState } from "../../lib/accounts/account-state.utils";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { BETA_PAGES, Page } from "../../lib/state/state.constants";
  import { account, app } from "../../lib/state/app.svelte";
  import { isAccountPage } from "../../lib/state/router";
  import { run } from "../../lib/state/session";
  import { wideLayout } from "../../lib/state/viewport.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Avatar from "../ui/Avatar.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import AccountStatusBadges from "../ui/AccountStatusBadges.svelte";
  import BetaBadge from "../ui/BetaBadge.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import QuietWindowBadge from "../ui/QuietWindowBadge.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { cn } from "$lib/utils";
  import UpdateBadge from "../updates/UpdateBadge.svelte";
  import UpdateConfirmDialog from "../updates/UpdateConfirmDialog.svelte";
  import ShellControls from "./ShellControls.svelte";
  import { fitLine } from "./fit-line.utils";
  import { Tight } from "./layout.constants";

  type TopbarPropsType = { title: string; section: string | null };

  let { title, section }: TopbarPropsType = $props();

  const current = $derived(isAccountPage(app.page) ? account(app.selectedAccount) : null);

  const paused = $derived(
    current !== null && accountState(current, ticker.now) === AccountState.PAUSED,
  );

  let tight = $state(Tight.NONE);
  const farmed = $derived(
    tight >= Tight.FARMED ? Number.POSITIVE_INFINITY : tight >= Tight.ONE_FARMED ? 1 : 0,
  );

  let refreshing = $state(false);

  const refreshAccount = async (id: string): Promise<void> => {
    refreshing = true;
    await run({ command: CommandName.REFRESH_ACCOUNT, account_id: id });
    refreshing = false;
  };
</script>

<!-- ! One line beside the sidebar, in every language: what lacks room is said shorter, in the order of
`Tight`. No badge ever goes: one left with its icon says its words in its tip. The page's name goes
last, as the sidebar marks it too. -->
<header
  class={cn(
    // ! A badge that eases to its new width would be measured halfway.
    "flex min-h-14 items-center border-b bg-card px-6 py-2.5 max-md:px-3 **:data-meaning:transition-none",
    wideLayout.current && tight < Tight.SECOND_LINE ? "flex-nowrap" : "flex-wrap",
    tight >= Tight.LANGUAGE ? "gap-1.5" : "gap-2.5 max-md:gap-2",
  )}
  {@attach fitLine(Tight.SECOND_LINE, (step) => (tight = step))}
>
  {#if !wideLayout.current}
    <IconButton
      icon={IconName.MENU}
      label={t.nav_open_menu()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.MD}
      onclick={() => (app.navDrawer = true)}
    />
  {/if}
  {#if current}
    <Avatar url={accountPicture(current)} name={accountName(current)} size={AvatarSize.SM} />
  {/if}
  <h1 class="flex min-w-0 text-xl font-semibold max-md:text-lg">
    <Parts class="[&>.parts-row]:flex-nowrap">
      <Part><span class="truncate">{title}</span></Part>
      {#if section && wideLayout.current && tight < Tight.SECTION}<Part class="shrink-[100]">
          <span class="truncate">{section}</span>
        </Part>{/if}
    </Parts>
  </h1>
  {#if BETA_PAGES.has(app.page)}<BetaBadge />{/if}
  <span class="flex-1"></span>
  <UpdateBadge />
  {#if app.page !== Page.HOME}
    <QuietWindowBadge iconOnly={!wideLayout.current || tight >= Tight.STATE} />
  {/if}
  {#if current && (paused || wideLayout.current)}
    <span class={cn("contents", paused && "max-md:order-last max-md:flex max-md:basis-full")}>
      <AccountStatusBadges
        account={current}
        iconOnly={wideLayout.current ? { farmed, state: tight >= Tight.STATE } : undefined}
      />
    </span>
  {/if}
  {#if current}
    {#if current.status === AccountStatus.LOGIN_REQUIRED}
      <TextButton
        label={t.accounts_login_again()}
        icon={IconName.LOG_IN}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (app.loginDialog = true)}
      />
    {:else}
      <PauseControl accounts={[current]} scope={PauseScope.ACCOUNT} align={MenuAlign.RIGHT} />
      <IconButton
        icon={IconName.REFRESH}
        label={t.account_refresh()}
        busy={refreshing}
        disabled={current.status === AccountStatus.PAUSED}
        variant={ButtonVariant.DEFAULT}
        size={ButtonSize.MD}
        onclick={() => refreshAccount(current.id)}
      />
    {/if}
  {/if}
  {#if app.snapshot && wideLayout.current}
    <ShellControls
      snapshot={app.snapshot}
      align={MenuAlign.RIGHT}
      short={tight >= Tight.LANGUAGE}
    />
  {/if}
</header>

<UpdateConfirmDialog />
