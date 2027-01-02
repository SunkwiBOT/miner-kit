<script lang="ts">
  import type { OutcomeTitleType } from "../../../lib/bindings/OutcomeTitleType";
  import { Strategy } from "../../../lib/bindings/Strategy";
  import { accountName, accountPicture } from "../../../lib/accounts/account-name";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import {
    asTitle,
    mergeTitles,
    READY_TITLES,
    titlesText,
    titleText,
  } from "../../../lib/points/accepted-titles";
  import { strategyName } from "../../../lib/points/strategies";
  import { app } from "../../../lib/state/app.svelte";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import Dialog from "../../ui/Dialog.svelte";
  import FormField from "../../ui/FormField.svelte";
  import MultiSelect from "../../ui/MultiSelect.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";

  // ! Several lists at once, ready ones and those of the other strategies, added to `own` or put in
  // its place.
  type AddTitlesDialogPropsType = {
    open: boolean;
    strategyId: string;
    own: readonly OutcomeTitleType[];
    onsave: (titles: OutcomeTitleType[]) => void;
    onclose: () => void;
  };

  let { open, strategyId, own, onsave, onclose }: AddTitlesDialogPropsType = $props();

  type TitleListType = {
    value: string;
    label: string;
    description: string;
    group: string;
    titles: OutcomeTitleType[];
    image?: string | undefined;
  };

  const TITLES_IN_MENU = 6;

  const ready = (value: string, label: string, texts: readonly string[]): TitleListType => ({
    value,
    label,
    description: texts.map((text) => strong(text)).join(", "),
    group: t.titles_ready(),
    titles: texts.map(asTitle),
  });

  const lists = $derived<TitleListType[]>([
    ready("yes", t.titles_ready_yes({ count: number(READY_TITLES.yes.length) }), READY_TITLES.yes),
    ready("no", t.titles_ready_no({ count: number(READY_TITLES.no.length) }), READY_TITLES.no),
    ...(app.snapshot?.accounts ?? []).flatMap((account) => {
      const { strategies } = account.settings.channel_points;

      return strategies
        .filter(
          ({ id, predictions }) =>
            id !== strategyId &&
            predictions.strategy === Strategy.OUTCOME_TITLE &&
            predictions.outcome_titles.length > 0,
        )
        .map((strategy) => ({
          value: `${account.id} ${strategy.id}`,
          label: strategyName(strategy, strategies),
          description: `${accountName(account)} · ${titlesText(strategy.predictions.outcome_titles, TITLES_IN_MENU)}`,
          group: t.titles_of_strategies(),
          titles: strategy.predictions.outcome_titles,
          image: accountPicture(account),
        }));
    }),
  ]);

  let chosen = $state<string[]>([]);

  $effect.pre(() => {
    if (!open) {
      chosen = [];
    }
  });

  const maximum = $derived(coreLimits().bet_titles_max);
  // ! In the order they were picked: the first list that has a title says how it is compared.
  const titles = $derived(
    mergeTitles(...chosen.map((value) => lists.find((list) => list.value === value)?.titles ?? [])),
  );
  // ! What each button keeps: a list holds no more than its maximum.
  const replaced = $derived(titles.slice(0, maximum));
  const all = $derived(mergeTitles(own, titles));
  const added = $derived(all.slice(0, maximum));
  const fresh = $derived(added.length - own.length);

  const save = (next: OutcomeTitleType[]): void => onsave($state.snapshot(next));
</script>

<Dialog
  {open}
  title={t.titles_add_list()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <FormField id="title-lists" label={t.titles_lists()}>
    <MultiSelect
      values={chosen}
      options={lists}
      label={t.titles_lists()}
      allLabel={t.titles_all_lists()}
      noneLabel={t.titles_choose()}
      countLabel={(count) => t.titles_lists_count({ count: strong(number(count)) })}
      align={MenuAlign.LEFT}
      searchable={true}
      onchange={(next) => (chosen = next)}
    />
  </FormField>
  {#if titles.length > 0}
    <section class="flex flex-col gap-2" data-merged-titles>
      <h4 class="text-sm font-medium">{t.titles_merged()}</h4>
      <p class="rounded-lg border px-3 py-2 text-sm leading-6">
        {#each titles as title, index (title.title)}{#if index > 0},{" "}{/if}{#if title.enabled}<RichText
              text={titleText(title)}
            />{:else}<s class="text-muted-foreground">
              <RichText text={titleText(title)} />
            </s>{/if}{/each}
      </p>
      <p class="text-hint text-muted-foreground">
        <RichText
          text={t.titles_effect({
            fresh: strong(number(fresh)),
            total: strong(number(replaced.length)),
            own: strong(number(own.length)),
          })}
        />
      </p>
      {#if all.length > maximum}
        <p class="text-hint text-destructive">
          <RichText text={t.titles_maximum({ maximum: strong(maximum) })} />
        </p>
      {/if}
    </section>
  {/if}
  {#snippet footer()}
    <TextButton
      label={t.titles_replace()}
      icon={IconName.REFRESH}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={titles.length === 0}
      onclick={() => save(replaced)}
    />
    <TextButton
      label={t.titles_add()}
      icon={IconName.PLUS}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={fresh === 0}
      onclick={() => save(added)}
    />
  {/snippet}
</Dialog>
