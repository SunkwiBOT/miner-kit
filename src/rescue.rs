// ! The campaigns that would be missed if they waited their turn, and the place each takes in the
// queue: ahead of the ones that still have the time to finish after it, never of the ones the user
// put first. The user's own order is left as it is, only the queue made from it changes.

use jiff::SignedDuration;

// ! The turns are estimates (a stream ends, a minute is not credited): both what is rescued and what
// is passed keep this much time to spare. Changing the campaign farmed now asks for twice as much,
// so that a rescue is not begun and given up in turn.
const SPARE: SignedDuration = SignedDuration::from_mins(30);

// ! A campaign of the queue, in the user's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedCampaign {
    // ! The minutes it keeps the Drops slot once it is farmed.
    pub hold_minutes: u32,
    // ! It could be farmed right now: any other takes no time, and neither passes nor waits.
    pub ready: bool,
    // ! Placed by hand or pinned by the user: no campaign passes it.
    pub stays_first: bool,
    // ! The one farmed now.
    pub farmed: bool,
}

// ! A move to make in the queue, in the order they are given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rescue {
    pub from: usize,
    pub to: usize,
}

fn hold(campaign: &QueuedCampaign) -> SignedDuration {
    if campaign.ready {
        SignedDuration::from_mins(i64::from(campaign.hold_minutes))
    } else {
        SignedDuration::ZERO
    }
}

fn wait_before(queue: &[QueuedCampaign], order: &[usize]) -> SignedDuration {
    order
        .iter()
        .map(|&index| hold(&queue[index]))
        .fold(SignedDuration::ZERO, SignedDuration::saturating_add)
}

fn spare_to_wait(campaign: &QueuedCampaign) -> SignedDuration {
    if campaign.farmed {
        SPARE.saturating_add(SPARE)
    } else {
        SPARE
    }
}

// ! The time to spare asked of the campaigns it passes.
fn spare_to_pass(campaign: &QueuedCampaign) -> SignedDuration {
    if campaign.farmed {
        SPARE
    } else {
        SPARE.saturating_add(SPARE)
    }
}

// ! Whether a campaign whose turn comes after `wait` gives as much `pushed` later. One that gives
// nothing more either way has nothing to lose.
fn keeps_its_rewards(
    index: usize,
    wait: SignedDuration,
    pushed: SignedDuration,
    rewards: &impl Fn(usize, SignedDuration) -> usize,
) -> bool {
    rewards(index, wait.saturating_add(pushed)) >= rewards(index, wait)
}

// ! `rewards(index, wait)`: how many rewards the campaign still gives when it is farmed after that
// much watching. Each move comes with the campaign's place in `queue`.
pub fn rescues(
    queue: &[QueuedCampaign],
    rewards: impl Fn(usize, SignedDuration) -> usize,
) -> Vec<(usize, Rescue)> {
    let mut order: Vec<usize> = (0..queue.len()).collect();
    let mut moves = Vec::new();

    for index in 0..queue.len() {
        let campaign = &queue[index];
        let Some(from) = order.iter().position(|&at| at == index) else {
            continue;
        };
        let mut wait = wait_before(queue, &order[..from]);

        if !campaign.ready || wait.is_zero() {
            continue;
        }

        let best = rewards(index, SignedDuration::ZERO);
        let in_time = |wait: SignedDuration| {
            let spare = if wait.is_zero() {
                SignedDuration::ZERO
            } else {
                spare_to_wait(campaign)
            };

            rewards(index, wait.saturating_add(spare)) >= best
        };

        if in_time(wait) {
            continue;
        }

        let pushed = hold(campaign).saturating_add(spare_to_pass(campaign));

        for to in (0..from).rev() {
            let above = order[to];
            let passed = &queue[above];

            wait -= hold(passed);

            if passed.ready
                && (passed.stays_first || !keeps_its_rewards(above, wait, pushed, &rewards))
            {
                break;
            }

            if passed.ready && in_time(wait) {
                order.remove(from);
                order.insert(to, index);
                moves.push((index, Rescue { from, to }));

                break;
            }
        }
    }

    moves
}

// ! What the miner knows of the campaigns of its queue.
pub trait Queue<C> {
    fn id<'c>(&self, campaign: &'c C) -> &'c str;
    fn queued(&self, campaign: &C) -> QueuedCampaign;
    // ! How many rewards it still gives when it is farmed after that much watching.
    fn rewards(&self, campaign: &C, wait: SignedDuration) -> usize;
}

// ! Moves the campaigns that would be missed in `ranked`, each move told to `moved`, and gives the
// ids of those farmed ahead of their turn for that. `natural`: the user's own order, before the
// campaign farmed now took the lead of its equals.
pub fn rescue<T, C>(
    queue: &impl Queue<C>,
    ranked: &mut Vec<T>,
    natural: &[C],
    campaign: impl Fn(&T) -> C,
    mut moved: impl FnMut(Rescue),
) -> Vec<String> {
    let order: Vec<C> = ranked.iter().map(&campaign).collect();
    let queued = |campaigns: &[C]| -> Vec<QueuedCampaign> {
        campaigns.iter().map(|one| queue.queued(one)).collect()
    };
    let mut rescued = Vec::new();

    for (index, step) in rescues(&queued(&order), |index, wait| {
        queue.rewards(&order[index], wait)
    }) {
        let item = ranked.remove(step.from);

        ranked.insert(step.to, item);
        rescued.push(queue.id(&order[index]).to_owned());
        moved(step);
    }

    // ! A rescue once begun leads its equals as the campaign farmed now: it is still told as one.
    let Some(first) = ranked.first().map(&campaign) else {
        return rescued;
    };
    let first = queue.id(&first);
    let turn = natural.iter().position(|one| queue.id(one) == first);

    if let Some(turn) = turn.filter(|_| rescued.iter().all(|id| id != first)) {
        let ahead = queued(&natural[..=turn]);

        if ahead[turn].farmed
            && missed_at_its_turn(&ahead, |index, wait| queue.rewards(&natural[index], wait))
        {
            rescued.push(first.to_owned());
        }
    }

    rescued
}

// ! The places a move shifts: one more campaign is ahead of those it passed.
pub fn shift<'a>(places: impl Iterator<Item = &'a mut usize>, Rescue { from, to }: Rescue) {
    for place in places {
        if from != to && (to..=from).contains(place) {
            *place += 1;
        }
    }
}

// ! Whether `waiting` was passed by the campaign farmed now, `order` being the user's own.
pub fn was_passed<'a>(
    rescued: &[String],
    order: impl Iterator<Item = &'a str>,
    farmed: &str,
    waiting: &str,
) -> bool {
    let first = order.into_iter().find(|id| *id == farmed || *id == waiting);

    first == Some(waiting) && rescued.iter().any(|id| id == farmed)
}

// ! Whether the last campaign of the queue, farmed ahead of its turn, would be missed by waiting for
// it, while the ones ahead of it still have the time to finish after it.
pub fn missed_at_its_turn(
    queue: &[QueuedCampaign],
    rewards: impl Fn(usize, SignedDuration) -> usize,
) -> bool {
    let Some((campaign, ahead)) = queue.split_last() else {
        return false;
    };
    let mut wait = SignedDuration::ZERO;

    for (above, passed) in ahead.iter().enumerate() {
        if passed.ready && !keeps_its_rewards(above, wait, hold(campaign), &rewards) {
            return false;
        }

        wait = wait.saturating_add(hold(passed));
    }

    !wait.is_zero()
        && rewards(ahead.len(), wait.saturating_add(spare_to_wait(campaign)))
            < rewards(ahead.len(), SignedDuration::ZERO)
}
