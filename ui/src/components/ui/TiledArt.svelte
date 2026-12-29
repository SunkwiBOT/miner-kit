<script lang="ts">
  import { ROW_ART_CLASSES } from "./ui.constants";
  import { ART_TILES, type TiledArtKind } from "./picture.constants";

  type TiledArtPropsType = {
    url: string;
    kind: TiledArtKind;
    grey: boolean;
  };

  let { url, kind, grey }: TiledArtPropsType = $props();

  // ! An `<svg>` keeps its own size where a box would stretch between its insets.
  const ART_SIZE_CLASSES =
    "h-[calc(100%+2*var(--reorder-row-pad))] w-[calc(100%+var(--reorder-row-gap)+var(--reorder-row-edge))]";

  const uid = $props.id();
  const pattern = `tiles-${uid}`;

  const tile = $derived(ART_TILES[kind]);

  const spots = $derived([
    { x: 0, y: 0 },
    { x: tile.stepX, y: tile.stepY / 2 },
    { x: tile.stepX, y: tile.stepY / 2 - tile.stepY },
  ]);
</script>

<svg
  class={[ROW_ART_CLASSES, ART_SIZE_CLASSES, grey && "grayscale"]}
  aria-hidden="true"
  data-picture-layer
>
  <defs>
    <pattern id={pattern} width={tile.stepX * 2} height={tile.stepY} patternUnits="userSpaceOnUse">
      {#each spots as spot (spot.y)}
        <image
          href={url}
          x={spot.x}
          y={spot.y}
          width={tile.width}
          height={tile.height}
          preserveAspectRatio="xMidYMid slice"
        />
      {/each}
    </pattern>
  </defs>
  <rect width="100%" height="100%" fill="url(#{pattern})" />
</svg>
