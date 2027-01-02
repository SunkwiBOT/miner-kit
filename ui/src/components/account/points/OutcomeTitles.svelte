<script lang="ts">
  import { cn } from "$lib/utils";
  import type { OutcomeTitleType } from "../../../lib/bindings/OutcomeTitleType";
  import { TitleMatch } from "../../../lib/bindings/TitleMatch";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { asTitle, mergeTitles } from "../../../lib/points/accepted-titles";
  import TextButton from "../../ui/TextButton.svelte";
  import Tip from "../../ui/Tip.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import AddTitlesDialog from "./AddTitlesDialog.svelte";
  import TitleChips from "./TitleChips.svelte";
  import TitleTest from "./TitleTest.svelte";

  // ! The titles a strategy bets on, each asked whole or as a word of a longer one, and a field that
  // tries one. `strategyId`: whose they are.
  type OutcomeTitlesPropsType = {
    id: string;
    strategyId: string;
    titles: OutcomeTitleType[];
    onchange: (titles: OutcomeTitleType[]) => void;
  };

  let { id, strategyId, titles, onchange }: OutcomeTitlesPropsType = $props();

  let adding = $state(false);

  const problem = $derived(
    titles.length === 0
      ? t.outcome_titles_empty()
      : titles.some(({ enabled }) => enabled)
        ? undefined
        : t.outcome_titles_all_off(),
  );

  const turnMatch = (index: number): void =>
    onchange(
      titles.map((title, at) =>
        at === index
          ? {
              ...title,
              match: title.match === TitleMatch.EQUALS ? TitleMatch.CONTAINS : TitleMatch.EQUALS,
            }
          : title,
      ),
    );
</script>

{#snippet match(title: OutcomeTitleType, index: number)}
  {@const whole = title.match === TitleMatch.EQUALS}
  <Tip text={whole ? t.title_equals_hint() : t.title_contains_hint()}>
    {#snippet children(props)}
      <button
        {...props}
        type="button"
        class={cn(
          "shrink-0 border-r px-1.5 text-xs transition-colors hover:bg-accent focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring focus-visible:outline-solid",
          whole ? "text-muted-foreground" : "bg-info text-info-foreground",
        )}
        aria-label={`${whole ? t.title_match_equals() : t.title_match_contains()} ${title.title}`}
        data-title-match={title.match}
        onclick={() => turnMatch(index)}
      >
        {whole ? t.title_match_equals() : t.title_match_contains()}
      </button>
    {/snippet}
  </Tip>
{/snippet}

<TitleChips
  {id}
  label={t.outcome_titles()}
  hint={t.outcome_titles_hint()}
  error={problem}
  placeholder={t.outcome_titles_add()}
  items={titles}
  textOf={({ title }) => title}
  withTexts={(texts) => mergeTitles(titles, texts.map(asTitle))}
  lead={match}
  {onchange}
>
  {#snippet below()}
    <span>
      <TextButton
        label={t.titles_add_list()}
        icon={IconName.PLUS}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (adding = true)}
      />
    </span>
  {/snippet}
</TitleChips>
<TitleTest id="{id}-test" {titles} />
<AddTitlesDialog
  open={adding}
  {strategyId}
  own={titles}
  onsave={(next) => {
    adding = false;
    onchange(next);
  }}
  onclose={() => (adding = false)}
/>
