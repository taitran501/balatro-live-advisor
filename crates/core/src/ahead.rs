//! The shop ahead of a round: what's known of it before it opens. The page works that shop out
//! while the round's last hand scores and is paid out, so the rounds played for it are there when
//! it opens (`sim::remember_rounds`) and only what's on offer is left to value.

use crate::data::GameData;
use crate::engine::{Board, HandType};
use crate::save::{ItemCard, RunState, Screen, Shop};

/// The run as the shop after the round in play finds it, were the round won with the next hand (or
/// on its cash-out screen, won already): the hands and discards back, the blind beaten and paid,
/// what the round's end does to the jokers (`round_end`), its shop with a pack of each kind
/// (`packs`: what they hold is any shop's, most of the work) and `vouchers`, the ones on offer if
/// known (an ante's stays until it's bought).
///
/// `next`: the cards played next, by their places in the hand (the best play). If they win the
/// round, the jokers, too, are as that hand leaves them (Obelisk grown by it).
///
/// Not known before it's played: a card that breaks, what a joker pays at the round's end, the
/// next ante's boss once one is beaten (the shop is then worked out up to its Big Blind). None on
/// any other screen, or where the round ends the run.
pub fn shop_after(run: &RunState, data: &GameData, next: &[usize], vouchers: &[ItemCard]) -> Option<RunState> {
    let paid = run.screen == Screen::RoundEval;
    if !paid && run.blind_in_play().is_none() {
        return None;
    }
    // the blind's place: the one in play, or on the cash-out screen the last one beaten
    let at = run.blinds.iter().position(|b| b.state == "Current").or_else(|| if paid { run.blinds.iter().rposition(|b| b.state == "Defeated") } else { None })?;
    let boss = run.blinds[at].slot == "Boss";
    // (a boss's ante is over by its cash-out screen: `RunState::ante` is the next one there)
    let ante = run.ante + (boss && !paid) as i64;
    if boss && ante == run.win_ante + 1 {
        return None;
    }
    let mut r = run.clone();
    if !paid {
        play_next(&mut r, data, next);
        round_end(&mut r, boss);
    }
    let hands = (run.hands_left - !paid as i64).max(0);
    r.dollars += run.blinds[at].reward as f64 + hands as f64 * run.money_per_hand + run.discards_left as f64 * run.money_per_discard + run.interest(run.dollars, run.interest_amount, run.interest_cap) as f64;
    r.screen = Screen::Shop;
    r.ante = ante;
    r.current_blind = None;
    r.round_hand_size_delta = 0;
    (r.hands_left, r.discards_left, r.discards_used) = (run.round_hands, run.round_discards, 0);
    let back: Vec<_> = r.hand.drain(..).chain(r.discard_pile.drain(..)).collect();
    r.draw_pile.extend(back);
    for c in &mut r.draw_pile {
        c.debuff = false;
        c.face_down = false;
        c.played_this_ante &= !boss;
    }
    for h in r.hand_levels.values_mut() {
        h.played_this_round = 0;
    }
    if boss {
        r.blinds.retain(|b| b.slot != "Boss");
        for b in &mut r.blinds {
            b.state = "Upcoming".into();
            b.skip_tag = None;
            b.target = crate::save::blind_amount(ante, run.blind_scaling) * run.ante_scaling * if b.slot == "Big" { 1.5 } else { 1.0 };
        }
    } else {
        r.blinds[at].state = "Defeated".into();
    }
    r.open_pack.clear();
    r.shop = Some(Shop { jokers: vec![], other_cards: vec![], boosters: packs(), vouchers: if boss { vec![] } else { vouchers.to_vec() }, reroll_cost: run.base_reroll_cost, free_rerolls: 0 });
    Some(r)
}

/// Whether the cards at `next` win the round in play
pub fn wins(run: &RunState, data: &GameData, next: &[usize]) -> bool {
    let Some(left) = run.current_blind.as_ref().map(|b| b.target - b.scored) else { return false };
    if next.is_empty() || next.iter().any(|&i| i >= run.hand.len()) {
        return false;
    }
    let played: Vec<_> = next.iter().map(|&i| run.hand[i]).collect();
    let held: Vec<_> = (0..run.hand.len()).filter(|i| !next.contains(i)).map(|i| run.hand[i]).collect();
    crate::sim::board_after(&Board::from_run(run, data), &played, &held).2 >= left
}

/// The run's jokers and hands played after the cards at `next` are played, if that wins the round;
/// as they are if it doesn't (the hands after it aren't known)
fn play_next(r: &mut RunState, data: &GameData, next: &[usize]) {
    let Some(left) = r.current_blind.as_ref().map(|b| b.target - b.scored) else { return };
    if next.is_empty() || next.iter().any(|&i| i >= r.hand.len()) {
        return;
    }
    let played: Vec<_> = next.iter().map(|&i| r.hand[i]).collect();
    let held: Vec<_> = (0..r.hand.len()).filter(|i| !next.contains(i)).map(|i| r.hand[i]).collect();
    let was = Board::from_run(r, data);
    let (now, hand, score) = crate::sim::board_after(&was, &played, &held);
    if score < left {
        return;
    }
    let mut at = 0;
    r.jokers.retain_mut(|card| {
        at += 1;
        let Some(j) = now.jokers.iter().find(|j| j.id == at) else { return false };
        let old = &was.jokers[at as usize - 1];
        for (key, a, b) in [("mult", old.mult, j.mult), ("x_mult", old.x_mult, j.x_mult), ("yorick_discards", old.yorick_discards, j.yorick_discards), ("extra", old.extra.n, j.extra.n)] {
            if a != b {
                card.ability[key] = number(b);
            }
        }
        if old.extra.chips != j.extra.chips {
            card.ability["extra"]["chips"] = number(j.extra.chips);
        }
        true
    });
    r.hands_played += 1;
    if let Some(h) = r.hand_levels.iter_mut().find(|(name, _)| HandType::from_name(name) == Some(hand)).map(|(_, h)| h) {
        h.played += 1;
    }
    for &i in next {
        r.hand[i].played_this_ante = true;
    }
}

/// What a round's end does to the jokers (card.lua `Card:calculate_joker`, `end_of_round`; then
/// `Card:calculate_perishable`), as `whatif::round_end` has it: Popcorn and Turtle Bean shrink or
/// are eaten, Campfire is back to ×1 after a boss, a perishable's rounds count down. Gros Michel
/// and Cavendish are taken to last.
fn round_end(r: &mut RunState, boss: bool) {
    let hand_size = &mut r.hand_size;
    r.jokers.retain_mut(|j| {
        let n = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0);
        if !j.debuff {
            match j.key.as_str() {
                "j_popcorn" => {
                    let left = n(&j.ability["mult"]) - n(&j.ability["extra"]);
                    if left <= 0.0 {
                        return false;
                    }
                    j.ability["mult"] = number(left);
                }
                "j_turtle_bean" => {
                    let (size, less) = (n(&j.ability["extra"]["h_size"]), n(&j.ability["extra"]["h_mod"]));
                    let left = size - less;
                    *hand_size -= size.min(less) as i64;
                    if left <= 0.0 {
                        return false;
                    }
                    j.ability["extra"]["h_size"] = number(left);
                }
                "j_campfire" if boss => j.ability["x_mult"] = number(1.0),
                _ => {}
            }
        }
        if let Some(left) = j.perishable.as_mut().filter(|n| **n > 0) {
            *left -= 1;
            j.debuff |= *left == 0;
        }
        true
    });
}

/// A number as the save has it: 14 digits at most (Lua's `%.14g`), a whole one without a point
fn number(v: f64) -> serde_json::Value {
    let v: f64 = format!("{v:.13e}").parse().unwrap_or(v);
    if v.fract() == 0.0 { (v as i64).into() } else { v.into() }
}

/// A pack of each kind whose cards are valued by the rounds played with them. No Buffoon Pack: a
/// shop's draws from the joker pool come one after another (`advise::shop_options`), and with one
/// here the reroll's would be others than in a shop without
fn packs() -> Vec<ItemCard> {
    [("p_celestial_normal_1", "Celestial Pack", 4), ("p_arcana_normal_1", "Arcana Pack", 4), ("p_spectral_normal_1", "Spectral Pack", 4), ("p_standard_normal_1", "Standard Pack", 4)]
        .map(|(key, name, cost)| ItemCard { key: key.into(), name: name.into(), set: "Booster".into(), cost, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null })
        .to_vec()
}
