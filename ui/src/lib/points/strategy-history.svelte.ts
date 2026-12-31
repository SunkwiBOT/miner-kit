import { untrack } from "svelte";

import { fetchStrategyHistory } from "../api/client";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { StrategyBetType } from "../bindings/StrategyBetType";
import type { StrategyHistoryQueryType } from "../bindings/StrategyHistoryQueryType";
import type { StrategyHistoryResponseType } from "../bindings/StrategyHistoryResponseType";
import { toApiError } from "../errors/errors.utils";
import { ActivityPace, startActivityTimer } from "../state/activity.svelte";
import { failureToast } from "../state/toasts";
import { newestFirst } from "./strategies";
import { BETS_PAGE_SIZE } from "./strategies.constants";

// ! A bet with real points is told by an event, a virtual one by none: read again now and then.
const REFRESH_MS = 30_000;

export class StrategyHistoryFeed {
  bets = $state<StrategyBetType[]>([]);
  answer = $state<StrategyHistoryResponseType | null>(null);
  problem = $state<ErrorApiMessage | null>(null);
  loadingMore = $state(false);

  // ! An answer to older filters is dropped.
  #asked = 0;
  #query: () => StrategyHistoryQueryType;

  constructor(query: () => StrategyHistoryQueryType) {
    this.#query = query;

    const key = $derived(JSON.stringify(query()));
    let shown = "";

    $effect(() => {
      // ! The same filters in a new object are no new question.
      if (key === shown) {
        return;
      }

      shown = key;
      untrack(() => {
        this.bets = [];
        this.answer = this.answer && { ...this.answer, more: false };
        void this.refresh();
      });
    });
    $effect(() => startActivityTimer(REFRESH_MS, () => void this.refresh(), ActivityPace.REFRESH));
  }

  // ! As many as are shown, so a list read further down stays so; past the most the core gives at once,
  // the older ones stay as they were read.
  refresh = async (): Promise<void> => {
    const asked = ++this.#asked;

    try {
      const answer = await fetchStrategyHistory({
        ...this.#query(),
        limit: Math.max(BETS_PAGE_SIZE, this.bets.length),
      });

      if (asked === this.#asked) {
        const last = answer.bets.at(-1);
        const older =
          last && answer.more ? this.bets.filter((bet) => newestFirst(bet, last) > 0) : [];

        this.answer = older.length > 0 ? { ...answer, more: this.answer?.more ?? true } : answer;
        this.bets = [...answer.bets, ...older];
        this.problem = null;
      }
    } catch (e: unknown) {
      if (asked === this.#asked) {
        this.problem = toApiError(e).code;
      }
    }
  };

  loadMore = async (): Promise<void> => {
    const last = this.bets.at(-1);

    if (this.loadingMore || !last || !this.answer?.more) {
      return;
    }

    const asked = ++this.#asked;

    this.loadingMore = true;

    try {
      const answer = await fetchStrategyHistory({
        ...this.#query(),
        before_at: last.at,
        before_strategy: last.strategy_id,
        before_prediction: last.prediction_id,
        limit: BETS_PAGE_SIZE,
      });

      if (asked === this.#asked) {
        this.answer = answer;
        this.bets = [...this.bets, ...answer.bets];
      }
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      this.loadingMore = false;
    }
  };
}
