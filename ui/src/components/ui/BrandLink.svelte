<script lang="ts">
  import { BrandTermKind, type LinkTermType } from "../../lib/brands/brand-terms.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { addressTarget } from "./address-target.svelte";
  import BrandLogo from "./BrandLogo.svelte";
  import TextLink from "./TextLink.svelte";
  import { LinkMark, LinkSize } from "./link.constants";

  type BrandLinkPropsType = { term: LinkTermType; mark: LinkMark };

  let { term, mark }: BrandLinkPropsType = $props();

  const target = addressTarget();
</script>

{#snippet logo()}
  {#if term.kind === BrandTermKind.BRAND}<BrandLogo logo={term.brand.logo} />{/if}
{/snippet}

<!-- ! The one way a sentence draws our brands, every one underlined and bold with the external icon on
hover or focus: a brand with its logo and its name, a site's address and « the extension » without a
logo.
The `data-brand*` attributes are what the brand guard finds them by. -->
{#if term.kind === BrandTermKind.BRAND}
  <span class="contents" data-brand={term.brand.name}>
    <TextLink
      text={term.text}
      target={{ url: term.brand.url, mark }}
      size={LinkSize.MD}
      lead={logo}
    />
  </span>
{:else if term.kind === BrandTermKind.ADDRESS}
  {@const url = new URL(term.url).host === siteHost() ? (target?.() ?? term.url) : term.url}
  <span class="contents" data-brand-address>
    <TextLink text={term.text} target={{ url, mark }} size={LinkSize.MD} />
  </span>
{:else}
  <span class="contents" data-brand-extension>
    <TextLink text={term.text} target={{ url: term.url, mark }} size={LinkSize.MD} />
  </span>
{/if}
