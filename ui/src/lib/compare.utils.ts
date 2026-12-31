const isKeyed = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const everyKeyIn = (one: Record<string, unknown>, other: Record<string, unknown>): boolean =>
  Object.keys(one).every((key) => key in other || one[key] === undefined);

// ! What two plain values say, not how they are written: the order of their keys counts for nothing,
// and a key left out is one set to `undefined`.
export const sameValue = (a: unknown, b: unknown): boolean => {
  if (Object.is(a, b)) {
    return true;
  }

  if (!isKeyed(a) || !isKeyed(b) || Array.isArray(a) !== Array.isArray(b)) {
    return false;
  }

  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((item, index) => sameValue(item, b[index]));
  }

  return everyKeyIn(b, a) && Object.keys(a).every((key) => sameValue(a[key], b[key]));
};

// ! The first item of each key stays, in order: a keyed list never meets one key twice.
export const uniqueBy = <T>(items: readonly T[], key: (item: T) => string): T[] => {
  const seen = new Set<string>();

  return items.filter((item) => {
    const id = key(item);

    if (seen.has(id)) {
      return false;
    }

    seen.add(id);

    return true;
  });
};
