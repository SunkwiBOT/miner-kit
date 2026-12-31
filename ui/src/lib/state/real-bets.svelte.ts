import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { type AccountChangeType, newRealBets } from "./bulk.utils";

type RealBetsType = { account: AccountSnapshotType; strategies: string[] };

type RealBetsStateType = {
  asked: { bets: RealBetsType[]; answer: (agreed: boolean) => void } | null;
};

// ! The question asked before a change made to other accounts bets their real channel points.
export const realBets = $state<RealBetsStateType>({ asked: null });

export const answerRealBets = (agreed: boolean): void => {
  realBets.asked?.answer(agreed);
  realBets.asked = null;
};

// ! At once when none of them would start to bet; the user's word otherwise.
export const realBetsAgreed = (
  targets: { account: AccountSnapshotType; changes: AccountChangeType[] }[],
): Promise<boolean> => {
  const bets = targets.flatMap(({ account, changes }) => {
    const strategies = newRealBets(account, changes);

    return strategies.length > 0 ? [{ account, strategies }] : [];
  });

  return bets.length === 0
    ? Promise.resolve(true)
    : new Promise((answer) => (realBets.asked = { bets, answer }));
};
