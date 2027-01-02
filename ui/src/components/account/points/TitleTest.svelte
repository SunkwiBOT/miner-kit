<script lang="ts">
  import type { OutcomeTitleType } from "../../../lib/bindings/OutcomeTitleType";
  import { TitleMatch } from "../../../lib/bindings/TitleMatch";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { judgeTitle, TitleVerdict } from "../../../lib/points/accepted-titles";
  import { strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import FormField from "../../ui/FormField.svelte";
  import Icon from "../../ui/Icon.svelte";
  import RichText from "../../ui/RichText.svelte";

  // ! Whether an outcome with that title would be bet on, and which title of the list says so.
  type TitleTestPropsType = { id: string; titles: readonly OutcomeTitleType[] };

  let { id, titles }: TitleTestPropsType = $props();

  let tried = $state("");

  const answer = $derived(tried.trim() === "" ? null : judgeTitle(titles, tried));
  const accepted = $derived(answer?.verdict === TitleVerdict.ACCEPTED);

  const said = $derived.by((): string => {
    if (!answer?.by) {
      return t.title_test_refused();
    }

    const title = strong(answer.by.title);

    switch (answer.verdict) {
      case TitleVerdict.OFF:
        return t.title_test_off({ title });
      case TitleVerdict.PART:
        return t.title_test_part({ title, contains: strong(t.title_match_contains()) });
      default:
        return answer.by.match === TitleMatch.EQUALS
          ? t.title_test_equals({ title })
          : t.title_test_contains({ title });
    }
  });
</script>

<div class="flex flex-col gap-2 rounded-lg border bg-muted/35 p-3" data-title-test>
  <FormField {id} label={t.title_test_label()}>
    <Input {id} placeholder={t.title_test_placeholder()} autocomplete="off" bind:value={tried} />
  </FormField>
  <p class="flex min-h-[1lh] items-start gap-1.5 text-hint" role="status">
    {#if answer}
      <span
        class={[
          "flex h-[1lh] shrink-0 items-center",
          accepted ? "text-success-emphasis" : "text-destructive",
        ]}
      >
        <Icon name={accepted ? IconName.CIRCLE_CHECK : IconName.OCTAGON_X} size={16} />
      </span>
      <span><RichText text={said} /></span>
    {:else}
      <span class="text-muted-foreground">{t.title_test_hint()}</span>
    {/if}
  </p>
</div>
