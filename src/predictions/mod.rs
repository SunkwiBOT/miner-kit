// ! Channel points predictions, shared by both apps: the bet settings, the
// prediction as each platform's client reads it, the choice of a side and a
// stake, and the prediction history with its export.

pub mod bets;
pub mod decision;
pub mod desk;
pub mod event;
pub mod history;
pub mod journal;
pub mod losses;
pub mod own_bets;
pub mod settings;
pub mod store;
pub mod strategies;
pub mod titles;
pub mod upgrade;
pub mod virtual_bets;

pub use bets::{NoBet, StrategyResult};
pub use decision::{
    bet_time, checks, decide, odds_after, select_outcome, Around, Decision, Pick, Skip, Verdict,
    MAX_PREDICTION_POINTS, MIN_PREDICTION_POINTS,
};
pub use desk::{BetChannel, BetLoss, BettingDesk, LimitReached, Placing, Room, Unanswered};
pub use event::{PredictionEvent, PredictionOutcome};
pub use history::{
    render, BetResult, DecisionCheck, DecisionCheckKind, ExportFormat, OutcomeRecord,
    OutcomeSnapshot, PredictionRecord,
};
pub use losses::ChannelLoss;
pub use own_bets::OwnBets;
pub use settings::{
    BetFilter, BetRule, BetTiming, FilterBy, FilterOp, PredictionSettings, RuleShare, Strategy,
    BET_DELAY_SECONDS, BET_ELAPSED_SECONDS_MAX, BET_GAP_PERCENT, BET_LOSS_LIMIT_DEFAULT,
    BET_LOSS_LIMIT_MIN, BET_MIN_BETTORS, BET_MIN_ODDS, BET_MIN_ODDS_DEFAULT, BET_PERCENTAGE,
    BET_POINTS_MIN, BET_RULES_MAX, BET_RULE_CHANCE, BET_TIMING_PERCENT, BET_TITLES_MAX,
    BET_TITLE_MAX_LENGTH,
};
pub use store::{PredictionBet, PredictionDecision, PredictionExportFilter};
pub use strategies::{
    real_strategy, virtual_strategies, BetStrategy, STRATEGY_NAME_MAX_LENGTH,
    VIRTUAL_BALANCE_DEFAULT, VIRTUAL_BALANCE_MAX, VIRTUAL_BALANCE_MIN, VIRTUAL_STRATEGIES_MAX,
};
pub use titles::{OutcomeTitle, TitleFilter, TitleMatch};
pub use virtual_bets::VirtualBets;
