import type { OutcomeTitleType } from "../bindings/OutcomeTitleType";
import type { TitleFilterType } from "../bindings/TitleFilterType";
import { TitleMatch } from "../bindings/TitleMatch";
import { listAll, number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

const PLAIN_LETTERS: Readonly<Record<string, string>> = {
  ı: "i",
  ł: "l",
  ø: "o",
  đ: "d",
  ß: "ss",
  ς: "σ",
};

// ! Direction marks, zero-width characters and the signs that choose how an emoji is drawn.
const UNSEEN = /\p{Cf}|\ufe0e|\ufe0f/gu;

const PICTURES = /\p{Extended_Pictographic}|\p{Emoji_Modifier}|\p{Regional_Indicator}|\u20e3/gu;

// ! Not `\s`, which the core's spaces differ from.
const spaced = (text: string): string =>
  text
    .split(/\p{White_Space}+/u)
    .filter(Boolean)
    .join(" ");

const plainOf = (title: string): string =>
  spaced(
    title
      .replace(UNSEEN, "")
      .normalize("NFKD")
      .toLowerCase()
      .replace(/(?<!и)[\u0300-\u036f]/gu, "")
      .replace(/[ıłøđßς]/gu, (letter) => PLAIN_LETTERS[letter] ?? letter),
  ).normalize("NFC");

// ! One title, ready to be compared, from the closest reading to the loosest: `written`, case and
// spaces alone left out; `plain`, accents, look-alike letters and what cannot be seen too; `said`,
// emoji and end punctuation too. The core decides the bets by the same rules
// (`predictions::titles`): both change together.
type ReadingType = { written: string; plain: string; said: string };

export const readTitle = (title: string): ReadingType => {
  const plain = plainOf(title);

  return {
    written: spaced(title).toLowerCase(),
    plain,
    said: spaced(plain.replace(PICTURES, " "))
      .replace(/^[¿¡ ]+/u, "")
      .replace(/[.!?,;:。、 ]+$/u, ""),
  };
};

// ! Written without spaces between the words: none can be told apart by its letters.
const SPACELESS = ["Han", "Hiragana", "Katakana", "Thai", "Lao", "Khmer", "Myanmar"]
  .map((script) => `\\p{Script=${script}}`)
  .join("");
const SPACED_LETTER = `(?![${SPACELESS}])[\\p{L}\\p{N}\\p{M}]`;

// ! What a word goes on by, from the end of one part of a title to the start of the next. « 1.5 » is
// one number.
const JOINTS: readonly (readonly [end: RegExp, start: RegExp])[] = [
  [/.$/u, /^[\p{M}\p{Emoji_Modifier}]/u],
  [/\p{Nd}$/u, /^[.,]\p{Nd}/u],
  [/\p{Nd}[.,]$/u, /^\p{Nd}/u],
  [new RegExp(`${SPACED_LETTER}$`, "u"), new RegExp(`^${SPACED_LETTER}`, "u")],
];

const joined = (head: string, tail: string): boolean =>
  JOINTS.some(([end, start]) => end.test(head) && start.test(tail));

// ! `word` as whole words of `title`: « no » is in « No way », never in « Nobody ».
const holdsWord = (title: string, word: string): boolean => {
  for (let from = title.indexOf(word); from !== -1; from = title.indexOf(word, from + 1)) {
    const to = from + word.length;

    if (
      !joined(title.slice(0, from), title.slice(from)) &&
      !joined(title.slice(0, to), title.slice(to))
    ) {
      return true;
    }
  }

  return false;
};

const holds = (match: TitleMatch, title: string, wanted: string): boolean =>
  wanted !== "" && (match === TitleMatch.EQUALS ? title === wanted : holdsWord(title, wanted));

// ! As it is written, else when it says the same. A title made of emoji or punctuation alone says
// nothing without them.
const accepts = ({ title, match }: OutcomeTitleType, tried: ReadingType): boolean => {
  const wanted = readTitle(title);

  return (
    holds(match, tried.written, wanted.written) ||
    (wanted.said === ""
      ? holds(match, tried.plain, wanted.plain)
      : holds(match, tried.said, wanted.said))
  );
};

export enum TitleVerdict {
  ACCEPTED = "ACCEPTED",
  // ! It would be, by a title that is off, or by one asked whole.
  OFF = "OFF",
  PART = "PART",
  REFUSED = "REFUSED",
}

export const judgeTitle = (
  titles: readonly OutcomeTitleType[],
  tried: string,
): { verdict: TitleVerdict; by: OutcomeTitleType | null } => {
  const wanted = readTitle(tried);
  const on = titles.filter(({ enabled }) => enabled);
  const by = (verdict: TitleVerdict, found: OutcomeTitleType | undefined) =>
    found && { verdict, by: found };

  return (
    by(
      TitleVerdict.ACCEPTED,
      on.find((title) => accepts(title, wanted)),
    ) ??
    by(
      TitleVerdict.OFF,
      titles.find((title) => accepts(title, wanted)),
    ) ??
    by(
      TitleVerdict.PART,
      on.find((title) => accepts({ ...title, match: TitleMatch.CONTAINS }, wanted)),
    ) ?? { verdict: TitleVerdict.REFUSED, by: null }
  );
};

// ! What makes two texts of a list the same one: « Win 🔵 » and « Win 🔴 » are two.
const keyOf = (text: string): string => {
  const { plain } = readTitle(text);

  return plain.replace(/[.!?,;:。、 ]+$/u, "") || plain;
};

// ! Both by the text they hold, once each, the first one kept with its own switch and match.
const merged = <T>(lists: readonly (readonly T[])[], textOf: (item: T) => string): T[] => {
  const known = new Set<string>();

  return lists.flat().filter((item) => {
    const key = keyOf(textOf(item));
    const fresh = key !== "" && !known.has(key);

    known.add(key);

    return fresh;
  });
};

export const mergeTitles = (...lists: (readonly OutcomeTitleType[])[]): OutcomeTitleType[] =>
  merged(lists, ({ title }) => title);

export const mergeFilters = (...lists: (readonly TitleFilterType[])[]): TitleFilterType[] =>
  merged(lists, ({ text }) => text);

export const asTitle = (title: string): OutcomeTitleType => ({
  title,
  match: TitleMatch.EQUALS,
  enabled: true,
});

// ! What was typed or pasted, one title a line or between commas; « 10,000 » stays one. `pending`: a
// title still being typed, a last comma after a digit included.
export const typedTitles = (typed: string): { titles: string[]; pending: string } => {
  const parts = typed.split(/[\r\n，、]+|(?<!\d),|,(?=[^\d])/u);
  const pending = parts.pop() ?? "";

  return { titles: parts.map((part) => part.trim()).filter(Boolean), pending };
};

export const READY_TITLES = {
  yes: ["Yes", "Yep", "Yeah", "Oui", "Ouais", "Sí", "Sim", "Ja", "Да", "Tak", "Evet", "はい", "네"],
  no: [
    "No",
    "Nope",
    "Nah",
    "Non",
    "Nein",
    "Nee",
    "Não",
    "Nej",
    "Нет",
    "Nie",
    "Hayır",
    "いいえ",
    "아니요",
  ],
} as const;

const TITLES_NAMED = 4;

export const titleText = ({ title, match }: OutcomeTitleType): string =>
  match === TitleMatch.CONTAINS ? t.title_contains({ title: strong(title) }) : strong(title);

// ! The titles in use, the first ones by name.
export const titlesText = (titles: readonly OutcomeTitleType[], named = TITLES_NAMED): string => {
  const inUse = titles.filter(({ enabled }) => enabled).map(titleText);
  const more = inUse.length - named;

  return more > 0
    ? t.titles_more({
        titles: inUse.slice(0, named).join(", "),
        count: more,
        formattedCount: strong(number(more)),
      })
    : listAll(inUse);
};
