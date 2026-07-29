//! The acting man: ordinal value scale, wants, satisfaction, and consumption.

use std::fmt;

use crate::expect::PriceBelief;
use crate::good::{Gold, GoodId, Horizon, Stock, FOOD, GOLD};
use crate::marketability::MarketabilityAcceptance;

/// Stable colonist identity.
///
/// G0b widens the lab's bare `u32` to a `u64` that packs a generation into the
/// high 32 bits and the numeric index into the low 32 bits. A bare
/// `AgentId(212)` literal still compiles and still means *index 212,
/// generation 0*, because the literal infers `u64` and its high bits are zero.
/// For generation-0 ids the packed value equals the index, so `Ord` matches the
/// old `u32` ordering and every tape/CSV digit is unchanged. A regenerated id
/// (generation ≥ 1) sorts after its generation-0 ancestor and formats
/// distinguishably — a surface no existing golden can reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AgentId(pub u64);

impl AgentId {
    /// The numeric index — the low 32 bits. For lab casts this is the authored id.
    pub fn index(self) -> u32 {
        (self.0 & 0xFFFF_FFFF) as u32
    }

    /// The generation — the high 32 bits. Zero for every lab id.
    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }

    /// Pack an `(index, generation)` pair. `with_generation(n, 0) == AgentId(u64::from(n))`.
    pub fn with_generation(index: u32, generation: u32) -> Self {
        AgentId((u64::from(generation) << 32) | u64::from(index))
    }
}

impl fmt::Display for AgentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Generation-0 ids print exactly their index, byte-identical to the
        // pre-widening `u32` formatting every lab golden depends on. A
        // regenerated id gains a `#<gen>` suffix — a never-before-printed
        // surface, so it cannot move a golden.
        if self.generation() == 0 {
            write!(f, "{}", self.index())
        } else {
            write!(f, "{}#{}", self.index(), self.generation())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WantKind {
    Good(GoodId),
    Leisure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    pub kind: WantKind,
    pub horizon: Horizon,
    pub qty: u32,
    pub satisfied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Household,
    Producer,
    Trader,
    Capitalist,
    Worker,
    Consumer,
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Household => f.write_str("Household"),
            Role::Producer => f.write_str("Producer"),
            Role::Trader => f.write_str("Trader"),
            Role::Capitalist => f.write_str("Capitalist"),
            Role::Worker => f.write_str("Worker"),
            Role::Consumer => f.write_str("Consumer"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Agent {
    pub id: AgentId,
    pub scale: Vec<Want>,
    pub stock: Stock,
    pub gold: Gold,
    pub labor_capacity: u32,
    /// Lifetime diagnostic count of missed food units; it never affects planning.
    pub hunger_deficit: u32,
    pub roles: Vec<Role>,
    pub expect: Vec<PriceBelief>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Consumption {
    pub food_consumed: u32,
    pub hunger_deficit: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation {
    pub side: Side,
    pub good: GoodId,
    pub limit: Gold,
    pub qty: u32,
}

/// Which exit [`Agent::reservation_ask_for_money`] took. Every return path of that
/// rule has a variant here, and the rule itself is the `Price(p) => Some(p)`
/// projection of this, so a diagnostic reading it cannot drift from the executable
/// ask. Read-only: constructing one changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskOutcome {
    /// The reservation price the sale would need.
    Price(Gold),
    /// `good` is the money good, `qty` is zero, or the agent cannot part with `qty`.
    MoneyGoodOrNonHolder,
    /// Parting with the units would break a want ranked above the one they served.
    ProvisioningBreak,
    /// No money want at or above `lost_rank` would gain from the sale. This splits
    /// exactly TWO ways, not three: `provisioning_with_optional_money` marks a money
    /// want `provided` precisely when gold on hand covers it, so an "unprovided but
    /// covered by gold" state is unreachable. `in_range_money_wants == 0` is *no
    /// money want in range*; otherwise every in-range money want is already covered.
    /// The scan covers wants at or above `lost_rank` ONLY, never the whole scale.
    NoMoneyGain {
        /// The rank whose allocation of `good` the sale drops, or `scale_len` when it
        /// drops none — the before/after allocation delta in the only form the rule
        /// itself uses, and the bound on the scan below. Report it; never infer it
        /// from stock size (that inference is what impl-75 §−0 item 6 corrects).
        lost_rank: usize,
        /// Ranks on the scale, so `lost_rank == scale_len` reads as "the sale dropped
        /// no allocation" without a second lookup.
        scale_len: usize,
        /// Money wants the scan saw (at or above `lost_rank`).
        in_range_money_wants: usize,
        /// Of those, the ones already `provided` before the sale.
        provided_wants: usize,
        /// Gold on hand the cumulative requirement was tested against.
        gold: Gold,
        /// Total qty over the in-range money wants.
        cumulative_required: u64,
    },
    /// A defensive exit the rule's own preconditions make unreachable: removal after
    /// `can_remove`, `checked_add` overflow, or the post-price re-validation. Each
    /// site is debug-asserted; keeping them in their own bucket means a diagnostic
    /// never reports one of them as a real economic reason.
    DefensiveExit,
}

/// Which exit [`Agent::reservation_bid_for_money`] took. Every return path of that
/// rule has a variant here, and the rule itself is the `Price(p) => Some(p)`
/// projection of this, so a diagnostic reading it cannot drift from the executable
/// bid. Read-only: constructing one changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BidOutcome {
    /// The reservation price the purchase would justify.
    Price(Gold),
    /// `good` is the money good, or `qty` is zero. The guard's two STRUCTURAL
    /// disjuncts, split off from the third so [`Self::NoGold`] carries the
    /// destitution signal alone — merging them would corrupt it.
    MoneyGoodOrZeroQty,
    /// The bidder holds no money at all. Note the *caller's* framing decides what
    /// this means: quoted off a reserve-stripped clone (`Society::available_agent`)
    /// a fully-committed portfolio reads as zero gold too, which is a conflict, not
    /// destitution — the two are told apart at the call site, never here.
    NoGold,
    /// No unprovided `Now`/`Next` want for `good` — nothing the purchase would
    /// provision.
    NoUnprovidedTarget,
    /// Money already allocated to wants ranked above the target exhausts the
    /// balance, leaving a zero price.
    MoneyExhausts,
    /// The purchase leaves the target want still unprovided — `qty` does not cover
    /// its shortfall.
    TargetNotProvisioned,
    /// A defensive exit the rule's own preconditions make unreachable: either
    /// `checked_sub` (the protected money is a sub-total of the same balance, and
    /// the price is a difference from it), or a preservation-only failure (added
    /// stock is monotone and the retained gold reconstructs the pre-target money
    /// allocation exactly). Each site is debug-asserted; keeping them in their own
    /// bucket means a diagnostic never reports one of them as a real economic
    /// reason.
    DefensiveExit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TickProvisions {
    pub(crate) provided: Vec<bool>,
    pub(crate) allocated: Vec<u32>,
    pub(crate) reserved: Vec<(GoodId, u32)>,
}

impl TickProvisions {
    pub(crate) fn new(wants: usize) -> Self {
        Self {
            provided: vec![false; wants],
            allocated: vec![0; wants],
            reserved: Vec::new(),
        }
    }

    pub(crate) fn mark(&mut self, index: usize) {
        if let Some(provided) = self.provided.get_mut(index) {
            *provided = true;
        }
    }

    pub(crate) fn allocated(&self, index: usize) -> u32 {
        self.allocated.get(index).copied().unwrap_or(0)
    }

    pub(crate) fn remaining_for(&self, index: usize, qty: u32) -> u32 {
        qty.saturating_sub(self.allocated(index))
    }

    pub(crate) fn allocate(&mut self, index: usize, qty: u32) {
        if qty == 0 {
            return;
        }
        if let Some(allocated) = self.allocated.get_mut(index) {
            *allocated = allocated.saturating_add(qty);
        }
    }

    pub(crate) fn is_fully_allocated(&self, index: usize, qty: u32) -> bool {
        self.remaining_for(index, qty) == 0
    }

    pub(crate) fn reserve(&mut self, good: GoodId, qty: u32) {
        reserve(&mut self.reserved, good, qty);
    }
}

impl Agent {
    pub fn clear_satisfaction(&mut self) {
        for want in &mut self.scale {
            want.satisfied = false;
        }
    }

    /// Clear tick-local satisfaction and mark on-hand `Next` goods provisioned.
    ///
    /// Higher-ranked `Now` wants reserve stock for the consumption pass but are
    /// not marked satisfied here. `Later` goods require a capital-using recipe
    /// in the simulator.
    pub fn recompute_satisfaction(&mut self) {
        self.recompute_satisfaction_for_money(GOLD);
    }

    pub fn recompute_satisfaction_without_money(&mut self) {
        self.recompute_satisfaction_with_optional_money(None);
    }

    pub fn recompute_satisfaction_for_money(&mut self, money_good: GoodId) {
        self.recompute_satisfaction_with_optional_money(Some(money_good));
    }

    fn recompute_satisfaction_with_optional_money(&mut self, money_good: Option<GoodId>) {
        self.clear_satisfaction();

        let mut reserved = Vec::new();
        let mut reserved_money = Gold::ZERO;
        let mut blocked_goods: Vec<GoodId> = Vec::new();
        let mut money_blocked = false;
        for want in &mut self.scale {
            if let WantKind::Good(good) = want.kind {
                if Some(good) == money_good {
                    if money_blocked {
                        continue;
                    }
                    if self.gold.saturating_sub(reserved_money).0 >= u64::from(want.qty) {
                        reserved_money = reserved_money.saturating_add(Gold(u64::from(want.qty)));
                        want.satisfied = true;
                    } else {
                        money_blocked = true;
                    }
                    continue;
                }

                if blocked_goods.contains(&good) {
                    continue;
                }
                match want.horizon {
                    Horizon::Now => {
                        if available_after_reserved(&self.stock, &reserved, good) >= want.qty {
                            reserve(&mut reserved, good, want.qty);
                        } else {
                            blocked_goods.push(good);
                        }
                    }
                    Horizon::Next => {
                        if available_after_reserved(&self.stock, &reserved, good) >= want.qty {
                            reserve(&mut reserved, good, want.qty);
                            want.satisfied = true;
                        } else {
                            blocked_goods.push(good);
                        }
                    }
                    Horizon::Later(_) => {}
                }
            }
        }
    }

    pub fn first_unsatisfied_rank(&self, kind: WantKind) -> Option<usize> {
        self.scale
            .iter()
            .position(|want| !want.satisfied && want.kind == kind)
    }

    pub fn first_unsatisfied_good_rank(&self, good: GoodId) -> Option<usize> {
        let provisions = provisioning(&self.scale, &self.stock, self.gold);
        self.scale.iter().enumerate().position(|(index, want)| {
            want.kind == WantKind::Good(good)
                && !provisions.provided.get(index).copied().unwrap_or(false)
        })
    }

    pub(crate) fn near_unsatisfied_goods_without_money(&self) -> Vec<GoodId> {
        let provisions = barter_provisioning(&self.scale, &self.stock);
        let max_good_id = self
            .scale
            .iter()
            .filter_map(|want| match want.kind {
                WantKind::Good(good) => Some(usize::from(good.0)),
                WantKind::Leisure => None,
            })
            .max()
            .unwrap_or(0);
        let mut first_unprovided_goods = vec![false; max_good_id.saturating_add(1)];
        let mut near_goods = Vec::new();
        for (index, want) in self.scale.iter().enumerate() {
            let WantKind::Good(good) = want.kind else {
                continue;
            };
            if want.satisfied
                || !matches!(want.horizon, Horizon::Now | Horizon::Next)
                || provisions.provided.get(index).copied().unwrap_or(false)
            {
                continue;
            }
            let seen = &mut first_unprovided_goods[usize::from(good.0)];
            if !*seen {
                *seen = true;
                near_goods.push(good);
            }
        }
        near_goods
    }

    pub(crate) fn stock_reserved_for_near_wants_for_money(
        &self,
        good: GoodId,
        money_good: GoodId,
    ) -> u32 {
        let provisions = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
        self.scale
            .iter()
            .enumerate()
            .filter(|(_, want)| {
                want.kind == WantKind::Good(good)
                    && match want.horizon {
                        Horizon::Now => !want.satisfied,
                        Horizon::Next => true,
                        Horizon::Later(_) => false,
                    }
            })
            .map(|(index, _)| provisions.allocated.get(index).copied().unwrap_or(0))
            .fold(0u32, u32::saturating_add)
    }

    /// Stock of `good` reserved to this agent's Now/Next wants under **barter**
    /// provisioning (no money) — the protected near allocation the barter
    /// preservation rule (`barter_swap_acceptable` / `preserved_near_allocations_above_target`)
    /// guards. Holdings above this are *offerable*: giving a unit keeps every
    /// equal-or-higher-priority near want at least as provisioned, so the offer
    /// generator can post it. Unlike the indirect-swap predicate, this is
    /// **target-independent** — it answers "is this good removable surplus", not
    /// "does the agent currently want some other good for it".
    pub fn stock_reserved_for_near_wants_barter(&self, good: GoodId) -> u32 {
        let provisions = barter_provisioning(&self.scale, &self.stock);
        self.scale
            .iter()
            .enumerate()
            .filter(|(_, want)| {
                want.kind == WantKind::Good(good)
                    && matches!(want.horizon, Horizon::Now | Horizon::Next)
            })
            .map(|(index, _)| provisions.allocated.get(index).copied().unwrap_or(0))
            .fold(0u32, u32::saturating_add)
    }

    pub fn first_unsatisfied_leisure_rank(&self) -> Option<usize> {
        self.first_unsatisfied_rank(WantKind::Leisure)
    }

    pub fn consume_now_wants(&mut self) -> Consumption {
        self.consume_now_wants_with_provisions().0
    }

    pub fn would_accept_buy(&self, good: GoodId, qty: u32, price: Gold) -> bool {
        self.would_accept_buy_for_money(good, qty, price, GOLD)
    }

    pub fn would_accept_buy_for_money(
        &self,
        good: GoodId,
        qty: u32,
        price: Gold,
        money_good: GoodId,
    ) -> bool {
        price > Gold::ZERO
            && self
                .reservation_bid_for_money(good, qty, money_good)
                .map(|reservation| price <= reservation)
                .unwrap_or(false)
    }

    pub fn would_accept_sell(&self, good: GoodId, qty: u32, price: Gold) -> bool {
        self.would_accept_sell_for_money(good, qty, price, GOLD)
    }

    pub fn would_accept_sell_for_money(
        &self,
        good: GoodId,
        qty: u32,
        price: Gold,
        money_good: GoodId,
    ) -> bool {
        price > Gold::ZERO
            && self
                // A hypothetical acceptance query, never the market-steering ask, so the
                // satiated-surplus rule (impl-76 / C3R.k) is OFF here.
                .reservation_ask_for_money(good, qty, money_good, false)
                .map(|reservation| price >= reservation)
                .unwrap_or(false)
    }

    pub fn reservation_bid(&self, good: GoodId, qty: u32) -> Option<Gold> {
        self.reservation_bid_for_money(good, qty, GOLD)
    }

    /// The executable bid, a thin projection of [`Self::reservation_bid_outcome`].
    /// Keeping the rule in ONE body means the diagnostic can never drift from the
    /// price the market actually reads.
    pub fn reservation_bid_for_money(
        &self,
        good: GoodId,
        qty: u32,
        money_good: GoodId,
    ) -> Option<Gold> {
        match self.reservation_bid_outcome(good, qty, money_good) {
            BidOutcome::Price(price) => Some(price),
            _ => None,
        }
    }

    /// WHY the bid rule returned what it did, over every one of its exits. Read-only
    /// and side-effect free; [`Self::reservation_bid_for_money`] is its `Some/None`
    /// projection.
    pub fn reservation_bid_outcome(
        &self,
        good: GoodId,
        qty: u32,
        money_good: GoodId,
    ) -> BidOutcome {
        // The executable guard is one three-disjunct test; it is split here ONLY so the
        // destitution disjunct gets its own bucket. Same short-circuit, same exit.
        if good == money_good || qty == 0 {
            return BidOutcome::MoneyGoodOrZeroQty;
        }
        if self.gold == Gold::ZERO {
            return BidOutcome::NoGold;
        }

        let before = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
        let Some(target) = self.first_unprovided_bid_target_index(good, &before) else {
            return BidOutcome::NoUnprovidedTarget;
        };

        let mut after_stock = self.stock.clone();
        after_stock.add(good, qty);

        let protected_money = allocated_money_before_rank(&self.scale, &before, target, money_good);
        let price = self.gold.checked_sub(protected_money);
        // Unreachable: `protected_money` is the sum of THIS balance's own money
        // allocations above `target`, which `provisioning_with_optional_money` caps at
        // the balance itself.
        debug_assert!(
            price.is_some(),
            "reservation bid: protected money exceeded the balance"
        );
        let Some(price) = price else {
            return BidOutcome::DefensiveExit;
        };
        if price == Gold::ZERO {
            return BidOutcome::MoneyExhausts;
        }
        let after_gold = self.gold.checked_sub(price);
        // Unreachable: `price` is itself `gold - protected_money`.
        debug_assert!(
            after_gold.is_some(),
            "reservation bid: gold - price underflowed"
        );
        let Some(after_gold) = after_gold else {
            return BidOutcome::DefensiveExit;
        };
        let after = provisioning_for_money(&self.scale, &after_stock, after_gold, money_good);

        let provisioned = after.provided.get(target).copied().unwrap_or(false);
        let preserved = preserved_above_target(&before.provided, &after.provided, target);
        // Unreachable, and asserted HERE — over both exits below — rather than inside the
        // `(true, false)` arm alone: `after` differs from `before` by added stock of `good`
        // (monotone for every want ranked above `target`) and by a retained balance that is
        // exactly the money those same ranks were allocated, so no want above the target can
        // lose its provision, WHATEVER happens at the target itself. Asserting it only
        // alongside `provisioned` would let a `(false, false)` break hide inside the ordinary
        // economic `TargetNotProvisioned` exit with nothing firing — the one thing this
        // milestone's buckets exist to prevent.
        debug_assert!(
            preserved,
            "reservation bid: preservation above the target failed"
        );
        match (provisioned, preserved) {
            (true, true) => BidOutcome::Price(price),
            // The reachable half of the executable `else`: the purchase did not cover
            // the target want's shortfall.
            (false, _) => BidOutcome::TargetNotProvisioned,
            // Preservation-only failure, kept in the defensive bucket so a diagnostic never
            // reports it as a real economic reason.
            (true, false) => BidOutcome::DefensiveExit,
        }
    }

    /// The exact scale target a money-priced bid for `good` would provision.
    /// This uses the same provisioning model and first-target precedence as
    /// [`Self::reservation_bid_for_money`] and has no side effects.
    pub(crate) fn first_unprovided_bid_target_for_money(
        &self,
        good: GoodId,
        money_good: GoodId,
    ) -> Option<&Want> {
        if good == money_good || self.gold == Gold::ZERO {
            return None;
        }
        let before = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
        let target = self.first_unprovided_bid_target_index(good, &before)?;
        self.scale.get(target)
    }

    fn first_unprovided_bid_target_index(
        &self,
        good: GoodId,
        provisions: &Provisioning,
    ) -> Option<usize> {
        self.scale.iter().enumerate().position(|(index, want)| {
            want.kind == WantKind::Good(good)
                && matches!(want.horizon, Horizon::Now | Horizon::Next)
                && !provisions.provided.get(index).copied().unwrap_or(false)
        })
    }

    pub fn reservation_ask(&self, good: GoodId, qty: u32) -> Option<Gold> {
        // The base rule: the satiated-surplus lever (impl-76 / C3R.k) is OFF.
        self.reservation_ask_for_money(good, qty, GOLD, false)
    }

    /// The executable ask, a thin projection of [`Self::reservation_ask_outcome`].
    /// Keeping the rule in ONE body means the diagnostic can never drift from the
    /// price the market actually reads.
    ///
    /// `satiated_surplus_ask` is the impl-76 / C3R.k lever (default off, threaded from
    /// [`crate::society::Society::satiated_surplus_ask`]): when true it prices a costless,
    /// fully money-satiated surplus at the minimal money unit instead of declining.
    pub fn reservation_ask_for_money(
        &self,
        good: GoodId,
        qty: u32,
        money_good: GoodId,
        satiated_surplus_ask: bool,
    ) -> Option<Gold> {
        match self.reservation_ask_outcome(good, qty, money_good, satiated_surplus_ask) {
            AskOutcome::Price(price) => Some(price),
            _ => None,
        }
    }

    /// WHY the ask rule returned what it did, over every one of its exits. Read-only
    /// and side-effect free; [`Self::reservation_ask_for_money`] is its `Some/None`
    /// projection. `satiated_surplus_ask` is the impl-76 / C3R.k lever (see that method).
    pub fn reservation_ask_outcome(
        &self,
        good: GoodId,
        qty: u32,
        money_good: GoodId,
        satiated_surplus_ask: bool,
    ) -> AskOutcome {
        if good == money_good || qty == 0 || !self.stock.can_remove(good, qty) {
            return AskOutcome::MoneyGoodOrNonHolder;
        }

        let before = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
        let mut removed_stock = self.stock.clone();
        let removed = removed_stock.remove(good, qty);
        // Unreachable: `can_remove(good, qty)` above already admitted this removal.
        debug_assert!(removed, "reservation ask: removal failed after can_remove");
        if !removed {
            return AskOutcome::DefensiveExit;
        }
        let after_without_price =
            provisioning_for_money(&self.scale, &removed_stock, self.gold, money_good);
        let lost_rank = self
            .scale
            .iter()
            .enumerate()
            .find(|(index, want)| {
                want.kind == WantKind::Good(good)
                    && before.allocated.get(*index).copied().unwrap_or(0)
                        > after_without_price
                            .allocated
                            .get(*index)
                            .copied()
                            .unwrap_or(0)
            })
            .map(|(index, _)| index)
            .unwrap_or(self.scale.len());

        if !preserved_above_target(&before.provided, &after_without_price.provided, lost_rank) {
            return AskOutcome::ProvisioningBreak;
        }

        let Some(price) = first_money_gain_price_at_or_above(
            &self.scale,
            &before.provided,
            self.gold,
            lost_rank,
            money_good,
        ) else {
            let outcome = no_money_gain_outcome(
                &self.scale,
                &before.provided,
                self.gold,
                lost_rank,
                money_good,
            );
            // impl-76 / C3R.k: under the lever a costless, fully money-satiated surplus is
            // priced at the minimal money unit instead of declined — returned HERE, at the
            // `NoMoneyGain` exit, NOT via the normal `Price` exit below (whose
            // `money_want_gained_at_or_above` debug_assert is false in this state). Cash-balance
            // (Mengerian) money demand does not satiate: a holder of a costless surplus weakly
            // gains from any positive money price. The posted quote still flows through
            // `ensure_ask`'s ordinary netting/shading — no forced fill, no credited goods.
            if satiated_surplus_ask && self.satiated_surplus_priced(good, &outcome) {
                return AskOutcome::Price(Gold(1));
            }
            return outcome;
        };
        let after_gold = self.gold.checked_add(price);
        // Unreachable: the price is a shortfall against wants the agent already carries,
        // so `gold + price` stays inside any reachable holding.
        debug_assert!(
            after_gold.is_some(),
            "reservation ask: gold + price overflowed"
        );
        let Some(after_gold) = after_gold else {
            return AskOutcome::DefensiveExit;
        };
        let after = provisioning_for_money(&self.scale, &removed_stock, after_gold, money_good);
        let preserved = preserved_above_target(&before.provided, &after.provided, lost_rank);
        let gained = money_want_gained_at_or_above(
            &self.scale,
            &before.provided,
            &after.provided,
            lost_rank,
            money_good,
        );
        if preserved && gained {
            AskOutcome::Price(price)
        } else {
            // Unreachable: `provided` is monotone in gold (money wants are filled greedily
            // from gold alone, `provisioning_with_optional_money` below), and `price` is
            // exactly the shortfall on the first unprovided in-range money want, so both
            // checks hold whenever a price was found.
            debug_assert!(
                false,
                "reservation ask: post-price validation failed (preserved={preserved}, gained={gained})"
            );
            AskOutcome::DefensiveExit
        }
    }

    /// impl-76 / C3R.k — the satiated-surplus gate. Holds when parting with the unit
    /// drops NO allocation (`lost_rank == scale_len`, a *costless* surplus), every
    /// in-range money want is already provided (fully money-satiated), the scan saw at
    /// least one NON-vacuous money want (`in_range > 0` AND `cumulative_required > 0` —
    /// a `qty == 0` want counts as `provided` yet is not real demand, so it must not
    /// license the price), the minimal payment fits in the holder's balance, and the good
    /// is NOT held against an unexpired positive-quantity future want (a `Later`-horizon
    /// want is not a *surplus*, so it stays HELD — spec §−0.5 item 9). Read-only; only
    /// ever consulted for the `NoMoneyGain` outcome.
    fn satiated_surplus_priced(&self, good: GoodId, outcome: &AskOutcome) -> bool {
        let AskOutcome::NoMoneyGain {
            lost_rank,
            scale_len,
            in_range_money_wants,
            provided_wants,
            cumulative_required,
            ..
        } = *outcome
        else {
            return false;
        };
        lost_rank == scale_len
            && in_range_money_wants > 0
            && provided_wants == in_range_money_wants
            && cumulative_required > 0
            && self.gold.checked_add(Gold(1)).is_some()
            && !self.has_unexpired_later_want(good)
    }

    /// Whether the value scale carries a `Horizon::Later` want for `good` — a unit saved
    /// against a future need, which the surplus gate must EXCLUDE (spec §−0.5 item 9).
    /// The scale is the current tick's scale, so any `Later` want on it is unexpired.
    fn has_unexpired_later_want(&self, good: GoodId) -> bool {
        self.scale.iter().any(|want| {
            want.kind == WantKind::Good(good)
                && want.qty > 0
                && matches!(want.horizon, Horizon::Later(_))
        })
    }

    pub fn would_accept_barter_swap(
        &self,
        give_good: GoodId,
        receive_good: GoodId,
        qty: u32,
    ) -> bool {
        self.would_accept_barter_swap_with_stock(&self.stock, give_good, receive_good, qty)
    }

    pub(crate) fn would_accept_barter_swap_with_stock(
        &self,
        stock: &Stock,
        give_good: GoodId,
        receive_good: GoodId,
        qty: u32,
    ) -> bool {
        barter_swap_acceptable(&self.scale, stock, give_good, receive_good, qty)
    }

    pub fn would_accept_indirect_barter_swap_with_stock(
        &self,
        stock: &Stock,
        give_good: GoodId,
        receive_good: GoodId,
        target_good: GoodId,
        qty: u32,
        marketability: MarketabilityAcceptance<'_>,
    ) -> bool {
        if give_good == receive_good
            || give_good == target_good
            || receive_good == target_good
            || qty == 0
            || !stock.can_remove(give_good, qty)
            || stock.get(receive_good).checked_add(qty).is_none()
        {
            return false;
        }
        if marketability.durability_aware_acceptance
            && !marketability
                .config
                .can_cover_holding_period(receive_good, qty)
        {
            return false;
        }

        let before = barter_provisioning(&self.scale, stock);
        let Some(target) = self.scale.iter().enumerate().position(|(index, want)| {
            want.kind == WantKind::Good(target_good)
                && matches!(want.horizon, Horizon::Now | Horizon::Next)
                && !before.provided.get(index).copied().unwrap_or(false)
        }) else {
            return false;
        };

        let mut after_stock = stock.clone();
        if !after_stock.remove(give_good, qty) {
            return false;
        }
        after_stock.add(receive_good, qty);
        let after = barter_provisioning(&self.scale, &after_stock);
        if !barter_swap_acceptable(&self.scale, &after_stock, receive_good, target_good, qty) {
            return false;
        }

        preserved_near_allocations_above_target(&self.scale, &before, &after, target)
    }

    pub(crate) fn money_reserved_for_near_wants_for_money(&self, money_good: GoodId) -> Gold {
        let provisions = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
        let reserved = self
            .scale
            .iter()
            .enumerate()
            .filter(|(_, want)| {
                want.kind == WantKind::Good(money_good)
                    && matches!(want.horizon, Horizon::Now | Horizon::Next)
            })
            .map(|(index, _)| u64::from(provisions.allocated.get(index).copied().unwrap_or(0)))
            .fold(0u64, u64::saturating_add);
        Gold(reserved)
    }
}

fn barter_swap_acceptable(
    scale: &[Want],
    stock: &Stock,
    give_good: GoodId,
    receive_good: GoodId,
    qty: u32,
) -> bool {
    if give_good == receive_good
        || qty == 0
        || !stock.can_remove(give_good, qty)
        || stock.get(receive_good).checked_add(qty).is_none()
    {
        return false;
    }

    let before = barter_provisioning(scale, stock);
    let mut after_stock = stock.clone();
    if !after_stock.remove(give_good, qty) {
        return false;
    }
    after_stock.add(receive_good, qty);
    let after = barter_provisioning(scale, &after_stock);

    let Some(target) = scale.iter().enumerate().position(|(index, want)| {
        want.kind == WantKind::Good(receive_good)
            && matches!(want.horizon, Horizon::Now | Horizon::Next)
            && !before.provided.get(index).copied().unwrap_or(false)
            && after.provided.get(index).copied().unwrap_or(false)
    }) else {
        return false;
    };

    preserved_near_allocations_above_target(scale, &before, &after, target)
}

impl Agent {
    pub(crate) fn consume_now_wants_with_provisions(&mut self) -> (Consumption, TickProvisions) {
        self.consume_now_wants_with_provisions_for_money(GOLD)
    }

    pub(crate) fn consume_now_wants_with_provisions_without_money(
        &mut self,
    ) -> (Consumption, TickProvisions) {
        let (consumption, allocations) = self.consume_now_wants_with_allocations(None);
        let provisions = self.provisions_after_consumption(&allocations);
        self.recompute_satisfaction_with_provisions_without_money(&provisions);

        (consumption, provisions)
    }

    pub(crate) fn consume_now_wants_with_provisions_for_money(
        &mut self,
        money_good: GoodId,
    ) -> (Consumption, TickProvisions) {
        let (consumption, allocations) = self.consume_now_wants_with_allocations(Some(money_good));
        let provisions = self.provisions_after_consumption(&allocations);
        self.recompute_satisfaction_with_provisions_for_money(&provisions, money_good);

        (consumption, provisions)
    }

    pub(crate) fn recompute_satisfaction_with_provisions(&mut self, provisions: &TickProvisions) {
        self.recompute_satisfaction_with_provisions_for_money(provisions, GOLD);
    }

    pub(crate) fn recompute_satisfaction_with_provisions_without_money(
        &mut self,
        provisions: &TickProvisions,
    ) {
        self.recompute_satisfaction_with_provisions_with_optional_money(provisions, None);
    }

    pub(crate) fn recompute_satisfaction_with_provisions_for_money(
        &mut self,
        provisions: &TickProvisions,
        money_good: GoodId,
    ) {
        self.recompute_satisfaction_with_provisions_with_optional_money(
            provisions,
            Some(money_good),
        );
    }

    fn recompute_satisfaction_with_provisions_with_optional_money(
        &mut self,
        provisions: &TickProvisions,
        money_good: Option<GoodId>,
    ) {
        self.clear_satisfaction();

        let mut reserved = Vec::new();
        let mut reserved_money = Gold::ZERO;
        let mut money_blocked = false;
        for (good, qty) in &provisions.reserved {
            reserve(&mut reserved, *good, *qty);
        }

        let stock = &self.stock;
        let mut blocked_goods: Vec<GoodId> = Vec::new();
        for (index, want) in self.scale.iter_mut().enumerate() {
            if provisions.provided.get(index).copied().unwrap_or(false) {
                if let WantKind::Good(good) = want.kind {
                    if Some(good) == money_good {
                        if self.gold.saturating_sub(reserved_money).0 >= u64::from(want.qty) {
                            reserved_money =
                                reserved_money.saturating_add(Gold(u64::from(want.qty)));
                        } else {
                            money_blocked = true;
                        }
                    }
                }
                continue;
            }

            if let WantKind::Good(good) = want.kind {
                if Some(good) == money_good {
                    if money_blocked {
                        continue;
                    }
                    if self.gold.saturating_sub(reserved_money).0 >= u64::from(want.qty) {
                        reserved_money = reserved_money.saturating_add(Gold(u64::from(want.qty)));
                        want.satisfied = true;
                    } else {
                        money_blocked = true;
                    }
                    continue;
                }

                if blocked_goods.contains(&good) {
                    continue;
                }
                let needed = provisions.remaining_for(index, want.qty);
                match want.horizon {
                    Horizon::Now => {
                        if needed > 0 {
                            blocked_goods.push(good);
                        }
                    }
                    Horizon::Next => {
                        if needed == 0 || available_after_reserved(stock, &reserved, good) >= needed
                        {
                            reserve(&mut reserved, good, needed);
                            want.satisfied = true;
                        } else {
                            blocked_goods.push(good);
                        }
                    }
                    Horizon::Later(_) => {}
                }
            }
        }

        for (want, provided) in self.scale.iter_mut().zip(&provisions.provided) {
            if *provided {
                want.satisfied = true;
            }
        }
    }

    fn consume_now_wants_with_allocations(
        &mut self,
        money_good: Option<GoodId>,
    ) -> (Consumption, Vec<u32>) {
        let mut consumption = Consumption::default();
        let mut allocations = vec![0; self.scale.len()];
        let mut reserved = Vec::new();

        for (index, want) in self.scale.iter_mut().enumerate() {
            if want.satisfied {
                if let WantKind::Good(good) = want.kind {
                    if Some(good) != money_good && matches!(want.horizon, Horizon::Next) {
                        reserve(&mut reserved, good, want.qty);
                    }
                }
                continue;
            }
            if let WantKind::Good(good) = want.kind {
                if Some(good) == money_good {
                    continue;
                }
                if matches!(want.horizon, Horizon::Next) {
                    let provisioned =
                        available_after_reserved(&self.stock, &reserved, good).min(want.qty);
                    reserve(&mut reserved, good, provisioned);
                    continue;
                }
            }
            if let WantKind::Good(good) = want.kind {
                if !matches!(want.horizon, Horizon::Now) {
                    continue;
                }
                if want.qty == 0 {
                    want.satisfied = true;
                    continue;
                }

                let consumed = available_after_reserved(&self.stock, &reserved, good).min(want.qty);
                if consumed > 0 {
                    self.stock.remove(good, consumed);
                    if good == FOOD {
                        consumption.food_consumed += consumed;
                    }
                    allocations[index] = consumed;
                }
                if consumed == want.qty {
                    want.satisfied = true;
                } else if good == FOOD {
                    let deficit = want.qty - consumed;
                    consumption.hunger_deficit += deficit;
                    self.hunger_deficit += deficit;
                }
            }
        }

        (consumption, allocations)
    }

    fn provisions_after_consumption(&self, consumed_by_want: &[u32]) -> TickProvisions {
        let mut provisions = TickProvisions::new(self.scale.len());
        for (index, want) in self.scale.iter().enumerate() {
            let consumed = consumed_by_want.get(index).copied().unwrap_or(0);
            if consumed > 0 {
                provisions.allocate(index, consumed);
            }
            if want.satisfied && matches!(want.horizon, Horizon::Now) {
                provisions.mark(index);
            }
        }
        provisions
    }
}

pub fn want_provisioned_by_holding(scale: &[Want], idx: usize, stock: &Stock, gold: Gold) -> bool {
    provisioning(scale, stock, gold)
        .provided
        .get(idx)
        .copied()
        .unwrap_or(false)
}

struct Provisioning {
    provided: Vec<bool>,
    allocated: Vec<u32>,
}

fn provisioning(scale: &[Want], stock: &Stock, gold: Gold) -> Provisioning {
    provisioning_for_money(scale, stock, gold, GOLD)
}

fn provisioning_for_money(
    scale: &[Want],
    stock: &Stock,
    gold: Gold,
    money_good: GoodId,
) -> Provisioning {
    provisioning_with_optional_money(scale, stock, Some((money_good, gold)))
}

fn barter_provisioning(scale: &[Want], stock: &Stock) -> Provisioning {
    provisioning_with_optional_money(scale, stock, None)
}

fn provisioning_with_optional_money(
    scale: &[Want],
    stock: &Stock,
    money: Option<(GoodId, Gold)>,
) -> Provisioning {
    let mut provided = vec![false; scale.len()];
    let mut allocated = vec![0; scale.len()];
    let mut reserved = Vec::new();
    let mut blocked_goods: Vec<GoodId> = Vec::new();
    let mut reserved_money = Gold::ZERO;
    let mut money_blocked = false;

    for (index, want) in scale.iter().enumerate() {
        let WantKind::Good(good) = want.kind else {
            continue;
        };

        if let Some((money_good, gold)) = money {
            if good == money_good {
                if money_blocked {
                    continue;
                }
                let available = gold
                    .saturating_sub(reserved_money)
                    .0
                    .min(u64::from(want.qty));
                let available_qty = u32::try_from(available).unwrap_or(u32::MAX);
                if available > 0 {
                    reserved_money = reserved_money.saturating_add(Gold(available));
                    allocated[index] = available_qty;
                }
                if available == u64::from(want.qty) {
                    provided[index] = true;
                } else {
                    money_blocked = true;
                }
                continue;
            }
        }

        if blocked_goods.contains(&good) {
            continue;
        }
        if matches!(want.horizon, Horizon::Later(_)) {
            continue;
        }
        let available = available_after_reserved(stock, &reserved, good).min(want.qty);
        if available > 0 {
            reserve(&mut reserved, good, available);
            allocated[index] = available;
        }
        if available == want.qty {
            provided[index] = true;
        } else {
            blocked_goods.push(good);
        }
    }

    Provisioning {
        provided,
        allocated,
    }
}

fn preserved_above_target(before: &[bool], after: &[bool], target: usize) -> bool {
    before
        .iter()
        .zip(after)
        .take(target)
        .all(|(was, now)| !*was || *now)
}

fn preserved_near_allocations_above_target(
    scale: &[Want],
    before: &Provisioning,
    after: &Provisioning,
    target: usize,
) -> bool {
    scale.iter().enumerate().take(target).all(|(index, want)| {
        !matches!(want.horizon, Horizon::Now | Horizon::Next)
            || before.allocated.get(index).copied().unwrap_or(0)
                <= after.allocated.get(index).copied().unwrap_or(0)
    })
}

fn allocated_money_before_rank(
    scale: &[Want],
    before: &Provisioning,
    target: usize,
    money_good: GoodId,
) -> Gold {
    let grains = scale
        .iter()
        .enumerate()
        .take(target)
        .filter(|(_, want)| want.kind == WantKind::Good(money_good))
        .map(|(index, _)| u64::from(before.allocated.get(index).copied().unwrap_or(0)))
        .fold(0u64, u64::saturating_add);
    Gold(grains)
}

/// The money-want scan bound shared by the price search, its gain check, and the
/// `NoMoneyGain` decomposition: wants at or above `lost_rank` (that rank included),
/// or the whole scale when the sale dropped no allocation. One definition, so the
/// diagnostic reports exactly the range the rule scanned.
fn money_scan_upper(len: usize, lost_rank: usize) -> usize {
    if lost_rank >= len {
        len
    } else {
        lost_rank + 1
    }
}

/// The measured shape of the `first_money_gain_price_at_or_above` → `None` exit: where
/// the sale dropped an allocation (`lost_rank`), how many money wants the scan saw, how
/// many were already provided, and the gold the cumulative requirement was tested
/// against.
fn no_money_gain_outcome(
    scale: &[Want],
    before: &[bool],
    gold: Gold,
    lost_rank: usize,
    money_good: GoodId,
) -> AskOutcome {
    let upper = money_scan_upper(scale.len(), lost_rank);
    let mut in_range_money_wants = 0;
    let mut provided_wants = 0;
    let mut cumulative_required = 0u64;
    for (index, want) in scale.iter().enumerate().take(upper) {
        if want.kind != WantKind::Good(money_good) {
            continue;
        }
        in_range_money_wants += 1;
        cumulative_required = cumulative_required.saturating_add(u64::from(want.qty));
        if before.get(index).copied().unwrap_or(false) {
            provided_wants += 1;
        }
    }
    AskOutcome::NoMoneyGain {
        lost_rank,
        scale_len: scale.len(),
        in_range_money_wants,
        provided_wants,
        gold,
        cumulative_required,
    }
}

fn first_money_gain_price_at_or_above(
    scale: &[Want],
    before: &[bool],
    gold: Gold,
    lost_rank: usize,
    money_good: GoodId,
) -> Option<Gold> {
    let upper = money_scan_upper(scale.len(), lost_rank);
    let mut required = 0u64;

    for (index, want) in scale.iter().enumerate().take(upper) {
        if want.kind != WantKind::Good(money_good) {
            continue;
        }
        required = required.saturating_add(u64::from(want.qty));
        if before.get(index).copied().unwrap_or(false) || required <= gold.0 {
            continue;
        }
        return Some(Gold(required - gold.0));
    }

    None
}

fn money_want_gained_at_or_above(
    scale: &[Want],
    before: &[bool],
    after: &[bool],
    lost_rank: usize,
    money_good: GoodId,
) -> bool {
    let upper = money_scan_upper(scale.len(), lost_rank);
    scale
        .iter()
        .zip(before)
        .zip(after)
        .take(upper)
        .any(|((want, was), now)| want.kind == WantKind::Good(money_good) && !*was && *now)
}

fn available_after_reserved(stock: &Stock, reservations: &[(GoodId, u32)], good: GoodId) -> u32 {
    let reserved = reservations
        .iter()
        .filter(|(reserved_good, _)| *reserved_good == good)
        .map(|(_, qty)| *qty)
        .sum::<u32>();
    stock.get(good).saturating_sub(reserved)
}

fn reserve(reservations: &mut Vec<(GoodId, u32)>, good: GoodId, qty: u32) {
    if qty == 0 {
        return;
    }
    if let Some((_, reserved)) = reservations
        .iter_mut()
        .find(|(reserved_good, _)| *reserved_good == good)
    {
        *reserved = reserved.saturating_add(qty);
    } else {
        reservations.push((good, qty));
    }
}

#[cfg(test)]
mod tests {
    use super::{Agent, AgentId, AskOutcome, Want, WantKind};
    use crate::good::{Gold, Horizon, Stock, CLOTH, FOOD, GOLD, NET, SALT, WOOD};

    #[test]
    fn consume_now_wants_respects_scale() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(NET),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 1);
        assert_eq!(consumption.hunger_deficit, 1);
        assert!(agent.scale[0].satisfied);
        assert!(!agent.scale[1].satisfied);
        assert!(!agent.scale[2].satisfied);
        assert_eq!(agent.hunger_deficit, 1);
    }

    #[test]
    fn stock_does_not_satisfy_later_wants() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 10);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![Want {
                kind: WantKind::Good(FOOD),
                horizon: Horizon::Later(4),
                qty: 1,
                satisfied: false,
            }],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();

        assert!(!agent.scale[0].satisfied);
    }

    #[test]
    fn consume_now_wants_preserves_higher_ranked_next_food() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();
        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 0);
        assert_eq!(consumption.hunger_deficit, 1);
        assert_eq!(agent.stock.get(FOOD), 1);
        assert!(agent.scale[0].satisfied);
        assert!(!agent.scale[1].satisfied);
    }

    #[test]
    fn consume_now_wants_reserves_partial_higher_ranked_next_food() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 2,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();
        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 0);
        assert_eq!(consumption.hunger_deficit, 1);
        assert_eq!(agent.stock.get(FOOD), 1);
        assert!(!agent.scale[0].satisfied);
        assert!(!agent.scale[1].satisfied);
    }

    #[test]
    fn consume_now_wants_refreshes_lower_ranked_next_food() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();
        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 1);
        assert_eq!(consumption.hunger_deficit, 0);
        assert_eq!(agent.stock.get(FOOD), 0);
        assert!(agent.scale[0].satisfied);
        assert!(!agent.scale[1].satisfied);
    }

    #[test]
    fn consume_now_wants_does_not_double_reserve_consumed_now_food() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 2);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();
        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 1);
        assert_eq!(consumption.hunger_deficit, 0);
        assert_eq!(agent.stock.get(FOOD), 1);
        assert!(agent.scale[0].satisfied);
        assert!(agent.scale[1].satisfied);
    }

    #[test]
    fn provided_now_gold_does_not_satisfy_later_gold_again() {
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![
                Want {
                    kind: WantKind::Good(GOLD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: false,
                },
                Want {
                    kind: WantKind::Good(GOLD),
                    horizon: Horizon::Later(1),
                    qty: 1,
                    satisfied: false,
                },
            ],
            stock: Stock::new(3),
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold(1),
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        agent.recompute_satisfaction();
        agent.consume_now_wants();

        assert!(agent.scale[0].satisfied);
        assert!(!agent.scale[1].satisfied);
    }

    #[test]
    fn consume_now_wants_consumes_available_partial_qty() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![Want {
                kind: WantKind::Good(FOOD),
                horizon: Horizon::Now,
                qty: 2,
                satisfied: false,
            }],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 1);
        assert_eq!(consumption.hunger_deficit, 1);
        assert_eq!(agent.stock.get(FOOD), 0);
        assert!(!agent.scale[0].satisfied);
        assert_eq!(agent.hunger_deficit, 1);
    }

    #[test]
    fn consume_now_wants_consumes_non_food_stock() {
        let mut stock = Stock::new(3);
        stock.add(NET, 1);
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![Want {
                kind: WantKind::Good(NET),
                horizon: Horizon::Now,
                qty: 1,
                satisfied: false,
            }],
            stock,
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        let consumption = agent.consume_now_wants();

        assert_eq!(consumption.food_consumed, 0);
        assert_eq!(consumption.hunger_deficit, 0);
        assert_eq!(agent.stock.get(NET), 0);
        assert!(agent.scale[0].satisfied);
    }

    #[test]
    fn consume_now_wants_preserves_satisfied_leisure() {
        let mut agent = Agent {
            id: AgentId(1),
            scale: vec![Want {
                kind: WantKind::Leisure,
                horizon: Horizon::Now,
                qty: 1,
                satisfied: true,
            }],
            stock: Stock::new(3),
            labor_capacity: 0,
            hunger_deficit: 0,
            gold: crate::good::Gold::ZERO,
            roles: vec![crate::agent::Role::Household],
            expect: Vec::new(),
        };

        let consumption = agent.consume_now_wants();

        assert_eq!(consumption, Default::default());
        assert!(agent.scale[0].satisfied);
    }

    #[test]
    fn reservation_bid_respects_scale() {
        let agent = market_agent(
            Gold(10),
            Stock::new(3),
            vec![
                good_want(GOLD, Horizon::Later(1)),
                good_want(GOLD, Horizon::Later(1)),
                good_want(GOLD, Horizon::Later(1)),
                good_want(FOOD, Horizon::Next),
            ],
        );

        assert_eq!(agent.reservation_bid(FOOD, 1), Some(Gold(7)));
        assert!(agent.would_accept_buy(FOOD, 1, Gold(7)));
        assert!(!agent.would_accept_buy(FOOD, 1, Gold(8)));
    }

    #[test]
    fn reservation_ask_respects_scale() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                good_want(FOOD, Horizon::Next),
                good_want(GOLD, Horizon::Later(1)),
            ],
        );

        assert_eq!(agent.reservation_ask(FOOD, 1), None);

        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                good_want(GOLD, Horizon::Later(1)),
                good_want(FOOD, Horizon::Next),
            ],
        );

        assert_eq!(agent.reservation_ask(FOOD, 1), Some(Gold(1)));
        assert!(agent.would_accept_sell(FOOD, 1, Gold(1)));
        assert!(!agent.would_accept_sell(FOOD, 1, Gold::ZERO));
    }

    #[test]
    fn would_accept_buy_uses_designated_money_good() {
        let agent = market_agent(Gold(3), Stock::new(6), vec![good_want(FOOD, Horizon::Next)]);

        assert!(agent.would_accept_buy_for_money(FOOD, 1, Gold(3), SALT));
        assert!(!agent.would_accept_buy_for_money(FOOD, 1, Gold(4), SALT));
        assert!(!agent.would_accept_buy_for_money(SALT, 1, Gold(1), SALT));
    }

    #[test]
    fn would_accept_sell_uses_designated_money_good() {
        let mut stock = Stock::new(6);
        stock.add(FOOD, 1);
        stock.add(SALT, 1);
        let agent = market_agent(Gold::ZERO, stock, vec![good_want(SALT, Horizon::Later(1))]);

        assert!(agent.would_accept_sell_for_money(FOOD, 1, Gold(1), SALT));
        assert!(!agent.would_accept_sell_for_money(FOOD, 1, Gold::ZERO, SALT));
        assert!(!agent.would_accept_sell_for_money(SALT, 1, Gold(1), SALT));
    }

    #[test]
    fn reservation_bid_never_exceeds_free_gold() {
        let agent = market_agent(
            Gold(2),
            Stock::new(3),
            vec![
                good_want(GOLD, Horizon::Later(1)),
                good_want(FOOD, Horizon::Next),
            ],
        );

        assert_eq!(agent.reservation_bid(FOOD, 1), Some(Gold(1)));
    }

    #[test]
    fn reservation_bid_preserves_partial_higher_ranked_gold() {
        let agent = market_agent(
            Gold(1),
            Stock::new(3),
            vec![
                Want {
                    kind: WantKind::Good(GOLD),
                    horizon: Horizon::Later(1),
                    qty: 2,
                    satisfied: false,
                },
                good_want(FOOD, Horizon::Next),
            ],
        );

        assert_eq!(agent.reservation_bid(FOOD, 1), None);
    }

    #[test]
    fn reservation_ask_preserves_partial_higher_ranked_stock() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 2,
                    satisfied: false,
                },
                good_want(GOLD, Horizon::Later(1)),
            ],
        );

        assert_eq!(agent.reservation_ask(FOOD, 1), None);
    }

    #[test]
    fn later_consumer_wants_are_not_bid_targets() {
        let agent = market_agent(
            Gold(5),
            Stock::new(3),
            vec![good_want(WOOD, Horizon::Later(1))],
        );

        assert_eq!(agent.reservation_bid(WOOD, 1), None);
    }

    #[test]
    fn dynamic_money_good_wants_are_satisfied_from_money_balance() {
        let mut agent = market_agent(
            Gold(2),
            Stock::new(6),
            vec![Want {
                kind: WantKind::Good(SALT),
                horizon: Horizon::Now,
                qty: 2,
                satisfied: false,
            }],
        );

        agent.recompute_satisfaction_for_money(SALT);

        assert!(agent.scale[0].satisfied);
        assert_eq!(agent.stock.get(SALT), 0);
    }

    #[test]
    fn legacy_gold_wrappers_still_match_existing_behavior() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 2);
        stock.add(WOOD, 1);
        let agent = market_agent(
            Gold(3),
            stock,
            vec![
                good_want(GOLD, Horizon::Now),
                good_want(FOOD, Horizon::Now),
                good_want(WOOD, Horizon::Next),
                good_want(GOLD, Horizon::Later(1)),
            ],
        );
        let mut wrapper_agent = agent.clone();
        let mut dynamic_agent = agent.clone();

        wrapper_agent.recompute_satisfaction();
        dynamic_agent.recompute_satisfaction_for_money(GOLD);
        assert_eq!(wrapper_agent.scale, dynamic_agent.scale);

        let wrapper_consumption = wrapper_agent.consume_now_wants_with_provisions();
        let dynamic_consumption = dynamic_agent.consume_now_wants_with_provisions_for_money(GOLD);
        assert_eq!(wrapper_consumption, dynamic_consumption);
        assert_eq!(wrapper_agent.stock, dynamic_agent.stock);
        assert_eq!(wrapper_agent.scale, dynamic_agent.scale);

        assert_eq!(
            agent.reservation_bid(FOOD, 1),
            agent.reservation_bid_for_money(FOOD, 1, GOLD)
        );
        assert_eq!(
            agent.reservation_ask(FOOD, 1),
            agent.reservation_ask_for_money(FOOD, 1, GOLD, false)
        );
    }

    #[test]
    fn near_unsatisfied_goods_skip_later_before_deduping() {
        let agent = market_agent(
            Gold::ZERO,
            Stock::new(6),
            vec![
                good_want(SALT, Horizon::Later(1)),
                good_want(SALT, Horizon::Now),
                good_want(CLOTH, Horizon::Next),
                good_want(SALT, Horizon::Next),
            ],
        );

        assert_eq!(
            agent.near_unsatisfied_goods_without_money(),
            vec![SALT, CLOTH]
        );
    }

    #[test]
    fn near_unsatisfied_goods_ignore_already_satisfied_current_wants() {
        let agent = market_agent(
            Gold::ZERO,
            Stock::new(6),
            vec![
                Want {
                    kind: WantKind::Good(SALT),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: true,
                },
                good_want(CLOTH, Horizon::Next),
            ],
        );

        assert_eq!(agent.near_unsatisfied_goods_without_money(), vec![CLOTH]);
    }

    #[test]
    fn barter_swap_accepts_ordinal_improvement() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(Gold::ZERO, stock, vec![good_want(WOOD, Horizon::Now)]);

        assert!(agent.would_accept_barter_swap(FOOD, WOOD, 1));
    }

    #[test]
    fn barter_swap_rejects_breaking_higher_ranked_provided_want() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                good_want(FOOD, Horizon::Next),
                good_want(WOOD, Horizon::Next),
            ],
        );

        assert!(!agent.would_accept_barter_swap(FOOD, WOOD, 1));
    }

    #[test]
    fn barter_swap_rejects_breaking_higher_ranked_partial_want() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Next,
                    qty: 2,
                    satisfied: false,
                },
                good_want(WOOD, Horizon::Next),
            ],
        );

        assert!(!agent.would_accept_barter_swap(FOOD, WOOD, 1));
    }

    #[test]
    fn barter_reserved_stock_counts_satisfied_now_wants() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                Want {
                    kind: WantKind::Good(FOOD),
                    horizon: Horizon::Now,
                    qty: 1,
                    satisfied: true,
                },
                good_want(WOOD, Horizon::Next),
            ],
        );

        assert_eq!(agent.stock_reserved_for_near_wants_barter(FOOD), 1);
        assert!(!agent.would_accept_barter_swap(FOOD, WOOD, 1));
    }

    #[test]
    fn barter_swap_rejects_same_good_and_missing_stock() {
        let mut stock = Stock::new(6);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![
                good_want(WOOD, Horizon::Now),
                good_want(CLOTH, Horizon::Next),
            ],
        );

        assert!(!agent.would_accept_barter_swap(FOOD, FOOD, 1));
        assert!(!agent.would_accept_barter_swap(SALT, CLOTH, 1));
    }

    #[test]
    fn barter_swap_treats_gold_as_ordinary_stock() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![Want {
                kind: WantKind::Good(GOLD),
                horizon: Horizon::Now,
                qty: 1,
                satisfied: false,
            }],
        );

        assert!(agent.would_accept_barter_swap(FOOD, GOLD, 1));
    }

    #[test]
    fn barter_swap_ignores_money_balance_for_stock_gold_wants() {
        let mut stock = Stock::new(3);
        stock.add(FOOD, 1);
        let agent = market_agent(
            Gold(1),
            stock,
            vec![
                good_want(GOLD, Horizon::Next),
                good_want(FOOD, Horizon::Next),
                good_want(GOLD, Horizon::Next),
            ],
        );

        assert!(agent.would_accept_barter_swap(FOOD, GOLD, 1));
    }

    fn market_agent(gold: Gold, stock: Stock, scale: Vec<Want>) -> Agent {
        Agent {
            id: AgentId(1),
            scale,
            stock,
            gold,
            labor_capacity: 0,
            hunger_deficit: 0,
            roles: vec![crate::agent::Role::Trader],
            expect: Vec::new(),
        }
    }

    fn good_want(good: crate::good::GoodId, horizon: Horizon) -> Want {
        Want {
            kind: WantKind::Good(good),
            horizon,
            qty: 1,
            satisfied: false,
        }
    }

    /// impl-76 / C3R.k: a fully money-satiated holder of a *costless* surplus (a good on
    /// no `Now`/`Next` want, so its sale drops no allocation). Two GOLD savings wants, both
    /// provisioned by the gold on hand — exactly the C3R.j money-satiation wall.
    fn satiated_surplus_agent() -> Agent {
        let mut stock = Stock::new(3);
        stock.add(NET, 1);
        market_agent(
            Gold(2),
            stock,
            vec![
                good_want(GOLD, Horizon::Later(1)),
                good_want(GOLD, Horizon::Later(1)),
            ],
        )
    }

    #[test]
    fn satiated_surplus_flag_off_still_declines() {
        let agent = satiated_surplus_agent();
        // The wall: fully money-satiated over the whole scale, costless surplus of NET.
        assert!(matches!(
            agent.reservation_ask_outcome(NET, 1, GOLD, false),
            AskOutcome::NoMoneyGain {
                lost_rank,
                scale_len,
                in_range_money_wants,
                provided_wants,
                cumulative_required,
                ..
            } if lost_rank == scale_len
                && in_range_money_wants == 2
                && provided_wants == 2
                && cumulative_required == 2
        ));
        // Projection property: off-flag, the executable ask matches the diagnostic.
        assert_eq!(agent.reservation_ask_for_money(NET, 1, GOLD, false), None);
        assert_eq!(agent.reservation_ask(NET, 1), None);
    }

    #[test]
    fn satiated_surplus_flag_on_prices_at_one() {
        let agent = satiated_surplus_agent();
        assert_eq!(
            agent.reservation_ask_outcome(NET, 1, GOLD, true),
            AskOutcome::Price(Gold(1)),
            "the lever prices the costless satiated surplus at the minimal money unit"
        );
        assert_eq!(
            agent.reservation_ask_for_money(NET, 1, GOLD, true),
            Some(Gold(1))
        );
    }

    #[test]
    fn satiated_surplus_rejects_unreceivable_minimum_price() {
        let mut agent = satiated_surplus_agent();
        agent.gold = Gold(u64::MAX);
        assert!(matches!(
            agent.reservation_ask_outcome(NET, 1, GOLD, true),
            AskOutcome::NoMoneyGain { .. }
        ));
        assert_eq!(
            agent.reservation_ask_for_money(NET, 1, GOLD, true),
            None,
            "the lever must not post an ask whose payment would overflow the seller balance"
        );
    }

    #[test]
    fn satiated_surplus_excludes_future_wanted_good() {
        // A NET unit saved against a `Later` want is not a *surplus*: the lever must not
        // flip its HOLD default to SELL (spec §−0.5 item 9).
        let mut stock = Stock::new(3);
        stock.add(NET, 1);
        let agent = market_agent(
            Gold(2),
            stock,
            vec![
                good_want(GOLD, Horizon::Later(1)),
                good_want(GOLD, Horizon::Later(1)),
                good_want(NET, Horizon::Later(4)),
            ],
        );
        assert!(matches!(
            agent.reservation_ask_outcome(NET, 1, GOLD, true),
            AskOutcome::NoMoneyGain { .. }
        ));
    }

    #[test]
    fn satiated_surplus_ignores_zero_qty_future_want() {
        let mut agent = satiated_surplus_agent();
        agent.scale.push(Want {
            kind: WantKind::Good(NET),
            horizon: Horizon::Later(4),
            qty: 0,
            satisfied: false,
        });
        assert_eq!(
            agent.reservation_ask_for_money(NET, 1, GOLD, true),
            Some(Gold(1)),
            "a zero-quantity future want reserves no stock and must not suppress the gate"
        );
    }

    #[test]
    fn satiated_surplus_rejects_vacuous_zero_qty_want() {
        // A `qty == 0` money want reads as `provided` but is not real demand, so
        // `in_range == provided` alone must NOT license the price.
        let mut stock = Stock::new(3);
        stock.add(NET, 1);
        let agent = market_agent(
            Gold::ZERO,
            stock,
            vec![Want {
                kind: WantKind::Good(GOLD),
                horizon: Horizon::Later(1),
                qty: 0,
                satisfied: false,
            }],
        );
        assert!(matches!(
            agent.reservation_ask_outcome(NET, 1, GOLD, true),
            AskOutcome::NoMoneyGain {
                cumulative_required: 0,
                ..
            }
        ));
    }
}
