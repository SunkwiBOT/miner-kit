// ! The picture a user draws for an account, by its seed: the page's own copy of the miner's drawing
// (`src/chosen_avatar.rs`, where its origin is told), so a new one shows at once, with no request.
import type { ChosenAvatarType } from "../bindings/ChosenAvatarType";

const SEED_BYTES = 16;
const GRID = 5;
const BACKGROUNDS = ["#e3d4ff", "#efe6ff", "#f4eefe"];
const COLORS = [
  "#1499da",
  "#159fbf",
  "#15a2a9",
  "#15a594",
  "#15a876",
  "#40a843",
  "#448ef4",
  "#7681f5",
  "#7a9f12",
  "#9975ea",
  "#9b9312",
  "#b18911",
  "#b46bd6",
  "#c67c11",
  "#ca62bb",
  "#d95c9a",
  "#de6811",
  "#e25a75",
  "#e45e4d",
];
const ROWS = ["ooxoo", "oxoxo", "oxxxo", "xooox", "xoxox", "xxoxx", "xxxxx"];
const FILLED = "x";

const draws = (seed: string, key: string): (() => number) => {
  let state = 0x811c9dc5;

  for (const letter of `${seed}:${key}`) {
    state = Math.imul(state ^ letter.charCodeAt(0), 0x01000193);
  }

  return () => {
    state = (state + 0x6d2b79f5) | 0;

    let mixed = Math.imul(state ^ (state >>> 15), state | 1);

    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);

    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32;
  };
};

const firstShuffled = (seed: string, key: string, colors: string[]): string => {
  const shuffled = [...colors];
  const draw = draws(seed, key);

  for (let last = shuffled.length - 1; last > 0; last--) {
    const other = Math.floor(draw() * (last + 1));

    [shuffled[last], shuffled[other]] = [shuffled[other], shuffled[last]];
  }

  return shuffled[0];
};

const rowOf = (seed: string, y: number): string =>
  ROWS[Math.floor(draws(seed, `row0${y + 1}Variant`)() * ROWS.length)];

export const chosenAvatar = (seed: string): ChosenAvatarType => {
  const cells = Array.from({ length: GRID }, (_, y) =>
    Array.from(rowOf(seed, y), (cell, x) => (cell === FILLED ? `M${x} ${y}h1v1h-1z` : "")).join(""),
  ).join("");
  const background = firstShuffled(seed, "backgroundColor", BACKGROUNDS);
  const color = firstShuffled(seed, "rowColor", COLORS);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${GRID} ${GRID}" shape-rendering="crispEdges"><path fill="${background}" d="M0 0h${GRID}v${GRID}H0z"/><path fill="${color}" d="${cells}"/></svg>`;

  return { seed, image: `data:image/svg+xml;base64,${btoa(svg)}` };
};

export const newAvatarSeed = (): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(SEED_BYTES)), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");
