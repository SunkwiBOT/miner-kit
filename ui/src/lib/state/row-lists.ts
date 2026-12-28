// ! The long lists on screen (`ListWindow`), which draw only the rows near the view: what asks for
// one of their rows from elsewhere (a link to it) goes through here.
type RowListType = {
  indexOf: (key: string) => number;
  reveal: (index: number) => Promise<void>;
};

export const rowLists = new Set<RowListType>();

// ! The list holding that row scrolls it into view, its own box or the page. False when no list on
// screen holds it.
export const revealRow = (key: string): boolean => {
  for (const list of rowLists) {
    const index = list.indexOf(key);

    if (index >= 0) {
      void list.reveal(index);

      return true;
    }
  }

  return false;
};
