import { FilterOp } from "../bindings/FilterOp";

export const FILTER_OP_SYMBOLS: Record<FilterOp, string> = {
  [FilterOp.GT]: ">",
  [FilterOp.GTE]: "≥",
  [FilterOp.LT]: "<",
  [FilterOp.LTE]: "≤",
};

export const U32_MAX = 4_294_967_295;
