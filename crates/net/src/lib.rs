//! The move AnteZero's network (namecallfilter/antezero, MIT) makes from a saved game. One
//! choice takes about ten milliseconds of one core.

mod dump;
mod model;

use std::collections::HashMap;
use std::path::Path;

use balatro_advisor::lua::{Key, Value};
use serde_json::{Value as J, json};
use sim::game::Game;
use sim::obs::{self, ObsBuf, Op, OpOptions};
use sim::{Action, CardMask};

/// The scored plays the network was trained to be offered; it never skips a blind.
const OPTIONS: OpOptions = OpOptions { candidates: 8, allow_skip: false };

pub struct Net {
    net: model::Net,
}

impl Net {
    /// From the file `tools/export_weights.py` writes.
    pub fn load(path: &Path) -> Result<Net, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Net { net: model::Net::read(&bytes)? })
    }

    /// The network's action in this state.
    fn action(&self, g: &mut Game) -> Option<Action> {
        g.update_derived();
        let mut buf = ObsBuf::new();
        let mut previews = Vec::new();
        let preview = obs::build_preview(g, &mut previews);
        let lay = obs::encode_with(g, &mut buf.as_mut(), false, preview);
        let mut list: Vec<Op> = Vec::new();
        obs::ops(g, &lay, OPTIONS, &mut list);
        obs::order_gain(g, &mut list);
        let ops: Vec<i32> = list.iter().flat_map(|o| o.ints()).collect();
        let ops_f: Vec<f32> = list.iter().flat_map(|o| o.feats).collect();
        let choice = self.net.choose(&model::Input {
            tok_i: &buf.tok_i,
            tok_f: &buf.tok_f,
            glob_i: &buf.glob_i,
            glob_f: &buf.glob_f,
            ops: &ops,
            ops_f: &ops_f,
            n_tokens: lay.n_tokens,
            n_hand: lay.hand,
        })?;
        obs::decode(g, list.get(choice.op)?, CardMask::from_bits(choice.cards), u8::try_from(choice.dest).ok())
    }

    /// The next action that is a move to the player, and its code: sorting or reordering the
    /// hand isn't one, so it is taken and the network asked again.
    fn next(&self, g: &mut Game) -> Result<(Action, String), String> {
        let mut tries = 0;
        loop {
            let action = self.action(g).ok_or("no move")?;
            let code = action.to_string();
            tries += 1;
            if tries == 8 || !matches!(code.split(' ').next(), Some("sort" | "move_hand")) {
                return Ok((action, code));
            }
            g.step(action).map_err(|e| e.to_string())?;
        }
    }

    /// The purchase a sale is for, if the network goes on to one.
    fn after_sale(&self, g: &mut Game, sale: Action, names: &Names) -> Option<J> {
        let mut action = sale;
        for _ in 0..4 {
            g.step(action).ok()?;
            let (next, code) = self.next(g).ok()?;
            match code.split(' ').next()? {
                "sell_joker" | "sell_consumable" => action = next,
                "buy" | "buy_use" | "redeem" | "open" | "pick" | "use" => return Some(words(&code, &dumped(g).ok()?, names)),
                _ => return None,
            }
        }
        None
    }

    /// The move for the save read: `{"verb", "what", "cards"}`, with `"then"` (the same three)
    /// for what a sale is for, or `{"error"}`.
    pub fn advise(&self, save: &Value) -> J {
        self.try_advise(save).unwrap_or_else(|e| json!({ "error": e }))
    }

    fn try_advise(&self, save: &Value) -> Result<J, String> {
        let state = dump::state_dump(save).ok_or("not a state to choose in")?;
        let parsed = sim::json::parse(&state.to_string()).map_err(|e| format!("state dump: {e}"))?;
        let mut g = Game::from_dump(&parsed).map_err(|e| e.to_string())?;
        g.set_tracing(false);

        // (a loaded run numbers new cards from the start again, so a `sort_id` is only one
        // card's within its area: a tarot you hold can share a card of the deck's)
        let areas = save.get("cardAreas").table().into_iter().flat_map(|t| &t.entries);
        let names: Names = areas
            .filter_map(|(key, area)| match key {
                Key::Str(name) => Some((name.clone(), area.get("cards"))),
                Key::Int(_) => None,
            })
            .flat_map(|(name, cards)| {
                cards.list().into_iter().filter_map(move |c| Some(((name.clone(), c.get("sort_id").int()?), label(c))))
            })
            .collect();

        let (action, code) = self.next(&mut g)?;
        let mut out = words(&code, &dumped(&mut g)?, &names);
        // (a sale alone says little)
        if code.starts_with("sell") {
            if let Some(then) = self.after_sale(&mut g, action, &names) {
                out["then"] = then;
            }
        }
        Ok(out)
    }
}

/// The simulator's state, to find the cards an action names.
fn dumped(g: &mut Game) -> Result<J, String> {
    serde_json::from_str(&g.to_dump().to_string()).map_err(|e| e.to_string())
}

/// Card names by the save's area and `sort_id`.
type Names = HashMap<(String, i64), String>;

/// A card's name as the player reads it.
fn label(c: &Value) -> String {
    let base = c.get("base");
    let called = c.get("label").str().unwrap_or("?");
    let (Some(suit), Some(value)) = (base.get("suit").str(), base.get("value").str()) else {
        return called.to_string();
    };
    let rank = match value {
        "Jack" => "J",
        "Queen" => "Q",
        "King" => "K",
        "Ace" => "A",
        other => other,
    };
    let suit = match suit {
        "Spades" => "♠",
        "Hearts" => "♥",
        "Clubs" => "♣",
        "Diamonds" => "♦",
        other => other,
    };
    if c.get("ability").get("set").str() == Some("Default") { format!("{rank}{suit}") } else { format!("{rank}{suit} ({called})") }
}

/// An action code ("play 5", "buy 1") as the move it is, with the names of its cards.
fn words(code: &str, now: &J, names: &Names) -> J {
    let mut parts = code.split(' ');
    let op = parts.next().unwrap_or_default();
    let n: Vec<u64> = parts.filter_map(|p| p.parse().ok()).collect();
    let first = n.first().copied().unwrap_or(0);
    let at = |area: &str, i: u64| -> String {
        // (the simulator spells the consumables' area right, the game doesn't)
        let dumped = if area == "consumeables" { "consumables" } else { area };
        let card = &now[dumped][i as usize];
        if card["facing"].as_str() == Some("back") {
            return match area {
                "hand" => format!("? #{}", i + 1),
                "jokers" => format!("Joker #{}", i + 1),
                _ => format!("Card #{}", i + 1),
            };
        }
        card["sort_id"].as_i64().and_then(|id| names.get(&(area.to_string(), id))).cloned().unwrap_or_else(|| "?".to_string())
    };
    let hand = |mask: u64| -> Vec<String> { (0..64).filter(|i| mask >> i & 1 == 1).map(|i| at("hand", i)).collect() };
    let targets = || n.get(1).map(|&m| hand(m)).unwrap_or_default();
    let simple = match op {
        "select" => Some("Play the blind"),
        "skip" => Some("Skip the blind"),
        "reroll" => Some("Reroll the shop"),
        "reroll_boss" => Some("Reroll the boss"),
        "end_shop" => Some("Next round"),
        "cash_out" => Some("Cash out"),
        "skip_pack" => Some("Skip the pack"),
        _ => None,
    };
    if let Some(verb) = simple {
        return json!({ "verb": verb });
    }
    match op {
        "play" => json!({"verb": "Play", "cards": hand(first)}),
        "discard" => json!({"verb": "Discard", "cards": hand(first)}),
        "buy" => json!({"verb": "Buy", "what": at("shop_jokers", first)}),
        "buy_use" => json!({"verb": "Buy and use", "what": at("shop_jokers", first), "cards": targets()}),
        "redeem" => json!({"verb": "Buy", "what": at("shop_vouchers", first)}),
        "open" => json!({"verb": "Open", "what": at("shop_booster", first)}),
        "sell_joker" => json!({"verb": "Sell", "what": at("jokers", first)}),
        "sell_consumable" => json!({"verb": "Sell", "what": at("consumeables", first)}),
        "use" => json!({"verb": "Use", "what": at("consumeables", first), "cards": targets()}),
        "pick" => json!({"verb": "Pick", "what": at("pack_cards", first), "cards": targets()}),
        "move_joker" => json!({"verb": "Move", "what": format!("{} to place {}", at("jokers", first), n.get(1).copied().unwrap_or(0) + 1)}),
        "move_hand" => json!({"verb": "Move", "what": format!("{} to place {}", at("hand", first), n.get(1).copied().unwrap_or(0) + 1)}),
        "sort" => json!({"verb": "Sort the hand", "what": if first != 0 { "by suit" } else { "by rank" }}),
        _ => json!({ "verb": code }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facedown_hand_cards_show_positions_only() {
        let mut names = Names::new();
        let labels = ["A♠", "Q♦", "9♥", "6♠", "5♥", "4♥", "2♥", "2♦"];
        let hand: Vec<J> = labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                let id = 100 + i as i64;
                names.insert(("hand".to_string(), id), (*lbl).to_string());
                json!({ "sort_id": id, "facing": "back" })
            })
            .collect();
        let now = json!({ "hand": hand });
        let out = words("play 151", &now, &names);
        assert_eq!(out["verb"], "Play");
        assert_eq!(out["cards"], json!(["? #1", "? #2", "? #3", "? #5", "? #8"]));
        let raw = out.to_string();
        for lbl in labels {
            assert!(!raw.contains(lbl), "leaked hidden card {lbl} in {raw}");
        }
    }

    #[test]
    fn mixed_facedown_and_faceup_hand() {
        let mut names = Names::new();
        names.insert(("hand".to_string(), 1), "A♠".to_string());
        names.insert(("hand".to_string(), 2), "Q♦".to_string());
        let now = json!({
            "hand": [
                { "sort_id": 1, "facing": "back" },
                { "sort_id": 2, "facing": "front" }
            ]
        });
        let out = words("play 3", &now, &names);
        assert_eq!(out["cards"], json!(["? #1", "Q♦"]));
    }

    #[test]
    fn facedown_joker_does_not_leak_name() {
        let mut names = Names::new();
        names.insert(("jokers".to_string(), 10), "Blueprint".to_string());
        let now = json!({
            "jokers": [{ "sort_id": 10, "facing": "back" }]
        });
        let out = words("sell_joker 0", &now, &names);
        assert_eq!(out["verb"], "Sell");
        assert_eq!(out["what"], "Joker #1");
        assert!(!out.to_string().contains("Blueprint"));
    }
}
