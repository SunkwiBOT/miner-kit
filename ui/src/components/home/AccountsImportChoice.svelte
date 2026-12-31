<script lang="ts">
  import type { MovedAccountRowType } from "../../lib/accounts/settings-file";
  import { accountName, accountPicture } from "../../lib/accounts/account-name";
  import { t } from "../../lib/i18n/i18n.svelte";
  import CheckList, { type CheckItemType } from "../ui/CheckList.svelte";
  import Setting from "../ui/Setting.svelte";

  // ! What a file brings, before anything is written: the accounts it adds, then those already here,
  // whose sign-in it replaces only where ticked.
  type AccountsImportChoicePropsType = {
    rows: MovedAccountRowType[];
    // ! Whether the file holds any setting, or only sign-ins.
    settings: boolean;
    selected: string[];
    replaceSettings: boolean;
    disabled: boolean;
  };

  let {
    rows,
    settings,
    selected = $bindable(),
    replaceSettings = $bindable(),
    disabled,
  }: AccountsImportChoicePropsType = $props();

  const item = ({ signIn, here }: MovedAccountRowType, hint: string): CheckItemType => ({
    value: signIn.id,
    label: accountName(here ?? signIn),
    image: here ? accountPicture(here) : signIn.avatar_url,
    hint,
    channel: null,
    disabled,
  });

  const added = $derived(
    rows
      .filter(({ here }) => here === null)
      .map((row) =>
        item(row, settings ? t.accounts_file_row_settings() : t.accounts_file_row_default()),
      ),
  );
  const present = $derived(
    rows
      .filter(({ here }) => here !== null)
      .map((row) =>
        item(
          row,
          selected.includes(row.signIn.id)
            ? t.accounts_file_row_replaced()
            : t.accounts_file_row_kept(),
        ),
      ),
  );

  const choose = (group: CheckItemType[], values: string[]): void => {
    selected = [...selected.filter((id) => !group.some(({ value }) => value === id)), ...values];
  };
</script>

{#snippet list(title: string, items: CheckItemType[])}
  <CheckList
    {items}
    selected={selected.filter((id) => items.some(({ value }) => value === id))}
    label={title}
    allLabel={t.common_select_all()}
    noneLabel={t.common_select_none()}
    search={t.select_search()}
    empty=""
    onchange={(values) => choose(items, values)}
  />
{/snippet}

{#if added.length > 0}
  <section class="flex flex-col gap-2" data-import-group="new">
    <h3 class="font-semibold">{t.accounts_file_new_title()}</h3>
    {@render list(t.accounts_file_new_title(), added)}
  </section>
{/if}
{#if present.length > 0}
  <section class="flex flex-col gap-2" data-import-group="here">
    <h3 class="font-semibold">{t.accounts_file_here_title()}</h3>
    <p class="text-muted-foreground">{t.accounts_file_here_hint()}</p>
    {@render list(t.accounts_file_here_title(), present)}
    {#if rows.some(({ here, changes }) => here !== null && changes)}
      <Setting
        title={t.accounts_file_replace_settings()}
        description={t.accounts_file_replace_settings_hint()}
        checked={replaceSettings}
        {disabled}
        onchange={(on) => (replaceSettings = on)}
      />
    {/if}
  </section>
{/if}
