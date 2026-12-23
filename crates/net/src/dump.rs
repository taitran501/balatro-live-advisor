//! A saved game as the state dump AnteZero's own mod gives (`mod/src/state.lua`), which its
//! simulator loads. What a save doesn't keep is left out.

use balatro_advisor::lua::{Key, Value};
use serde_json::{Map, Value as J, json};

/// A Lua value as JSON; a table is always an object.
fn js(v: &Value) -> J {
    match v {
        Value::Table(t) => J::Object(t.entries.iter().map(|(k, v)| (name(k), js(v))).collect()),
        other => other.to_json(),
    }
}

fn name(k: &Key) -> String {
    match k {
        Key::Int(i) => i.to_string(),
        Key::Str(s) => s.clone(),
    }
}

/// `v[k]`, or `default` without one.
fn or(v: &Value, k: &str, default: impl Into<J>) -> J {
    let found = v.get(k);
    if found.is_nil() { default.into() } else { js(found) }
}

fn entries(v: &Value) -> &[(Key, Value)] {
    v.table().map_or(&[], |t| &t.entries)
}

/// The keys of the entries that are there and not false, sorted.
fn keys_of(v: &Value) -> J {
    let mut keys: Vec<String> = entries(v).iter().filter(|(_, v)| v.truthy()).map(|(k, _)| name(k)).collect();
    keys.sort();
    json!(keys)
}

/// The fields of `v` that are among `names`.
fn pick(v: &Value, names: &[&str]) -> J {
    J::Object(names.iter().filter(|n| !v.get(n).is_nil()).map(|n| (n.to_string(), js(v.get(n)))).collect())
}

fn card(c: &Value) -> J {
    let (sf, ab) = (c.get("save_fields"), c.get("ability"));
    let mut t = Map::new();
    t.insert("key".into(), js(sf.get("center")));
    for k in ["sort_id", "cost", "sell_cost", "base_cost", "extra_cost"] {
        t.insert(k.into(), js(c.get(k)));
    }
    t.insert("debuff".into(), or(c, "debuff", false));
    t.insert("facing".into(), or(c, "facing", "front"));
    t.insert("added_to_deck".into(), or(c, "added_to_deck", false));
    if c.get("edition").truthy() {
        t.insert("edition".into(), js(c.get("edition").get("type")));
    }
    if c.get("seal").truthy() {
        t.insert("seal".into(), js(c.get("seal")));
    }
    if matches!(ab.get("set").str(), Some("Default" | "Enhanced")) {
        let b = c.get("base");
        t.insert("card".into(), js(sf.get("card")));
        t.insert("rank".into(), js(b.get("id")));
        t.insert("suit".into(), js(b.get("suit")));
        t.insert("bonus".into(), or(ab, "bonus", 0));
        t.insert("perma_bonus".into(), or(ab, "perma_bonus", 0));
        t.insert("times_played".into(), js(b.get("times_played")));
        t.insert("suit_nominal_original".into(), js(b.get("suit_nominal_original")));
    }
    let mut kept = Map::new();
    for (k, v) in entries(ab) {
        let k = name(k);
        if k == "consumeable" {
            continue;
        }
        match v {
            Value::Table(t) if k == "extra" => {
                let plain = t.entries.iter().filter(|(_, v)| v.table().is_none()).map(|(a, b)| (name(a), js(b)));
                kept.insert(k, J::Object(plain.collect()));
            }
            Value::Table(_) => {}
            other => {
                kept.insert(k, js(other));
            }
        }
    }
    t.insert("ability".into(), J::Object(kept));
    J::Object(t)
}

fn state_name(n: i64) -> Option<&'static str> {
    Some(match n {
        1 => "SELECTING_HAND",
        2 => "HAND_PLAYED",
        3 => "DRAW_TO_HAND",
        4 => "GAME_OVER",
        5 => "SHOP",
        6 => "PLAY_TAROT",
        7 => "BLIND_SELECT",
        8 => "ROUND_EVAL",
        9 => "TAROT_PACK",
        10 => "PLANET_PACK",
        15 => "SPECTRAL_PACK",
        17 => "STANDARD_PACK",
        18 => "BUFFOON_PACK",
        19 => "NEW_ROUND",
        _ => return None,
    })
}

/// The game's seed hash; a save keeps only 14 digits of it.
fn pseudohash(seed: &str) -> f64 {
    let bytes = seed.as_bytes();
    (1..=bytes.len()).rev().fold(1.0, |n, i| {
        let i_f = i as f64;
        ((1.1239285023 / n) * f64::from(bytes[i - 1]) * std::f64::consts::PI + std::f64::consts::PI * i_f) % 1.0
    })
}

/// `None` for a save that isn't at a point the game can be at.
pub fn state_dump(d: &Value) -> Option<J> {
    let (g, areas, blind) = (d.get("GAME"), d.get("cardAreas"), d.get("BLIND"));
    let (cr, rr) = (g.get("current_round"), g.get("round_resets"));
    let area = |n: &str| J::Array(areas.get(n).get("cards").list().into_iter().map(card).collect());
    let cfg = |n: &str, k: &str| js(areas.get(n).get("config").get(k));
    let state = state_name(d.get("STATE").int()?)?;
    let last_id = entries(areas).iter().flat_map(|(_, a)| a.get("cards").list()).filter_map(|c| c.get("sort_id").int()).max().unwrap_or(0);

    let mut rng = js(g.get("pseudorandom"));
    let seed = g.get("pseudorandom").get("seed").str()?;
    rng.as_object_mut()?.insert("hashed_seed".into(), json!(pseudohash(seed)));

    let mut boss = json!({
        "name": js(blind.get("name")), "chips": or(blind, "chips", 0), "disabled": or(blind, "disabled", false),
        "dollars": or(blind, "dollars", 0), "mult": or(blind, "mult", 0), "triggered": or(blind, "triggered", false),
        "prepped": or(blind, "prepped", false), "hands": keys_of(blind.get("hands")),
        "discards_sub": or(blind, "discards_sub", 0), "hands_sub": or(blind, "hands_sub", 0),
    });
    if blind.get("only_hand").truthy() {
        boss["only_hand"] = js(blind.get("only_hand"));
    }

    let hands: Map<String, J> = entries(g.get("hands"))
        .iter()
        .map(|(k, v)| (name(k), pick(v, &["level", "chips", "mult", "played", "played_this_round", "visible"])))
        .collect();
    let tags: Vec<J> = d
        .get("tags")
        .list()
        .into_iter()
        .map(|t| json!({"key": js(t.get("key")), "triggered": or(t, "triggered", false), "orbital": js(t.get("ability").get("orbital_hand"))}))
        .collect();
    let mut planets: Vec<String> = entries(g.get("consumeable_usage"))
        .iter()
        .filter(|(_, v)| v.get("set").str() == Some("Planet"))
        .map(|(k, _)| name(k))
        .collect();
    planets.sort();
    let mut orbital: Vec<(&Key, &Value)> = entries(g.get("orbital_choices")).iter().map(|(a, c)| (a, c)).collect();
    orbital.sort_by_key(|(a, _)| *a);
    let orbital: Vec<J> = orbital
        .into_iter()
        .map(|(a, c)| {
            let mut t = Map::new();
            t.insert("ante".into(), match a {
                Key::Int(i) => json!(i),
                Key::Str(s) => json!(s),
            });
            t.extend(entries(c).iter().map(|(k, v)| (name(k), js(v))));
            J::Object(t)
        })
        .collect();
    let used_packs: Vec<J> = cr.get("used_packs").list().into_iter().map(js).collect();
    let round_dollars = if cr.get("round_dollars").is_nil() { cr.get("dollars") } else { cr.get("round_dollars") };

    // (built in parts: one `json!` this large passes the macro's recursion limit)
    let mut s = Map::new();
    let mut part = |v: J| {
        if let J::Object(m) = v {
            // (what a save doesn't have is left out, not sent as null)
            s.extend(m.into_iter().filter(|(_, v)| !v.is_null()));
        }
    };
    part(json!({
        "state": state, "ante": js(rr.get("ante")), "round": js(g.get("round")), "dollars": js(g.get("dollars")),
        "chips": js(g.get("chips")), "hands_left": js(cr.get("hands_left")), "discards_left": js(cr.get("discards_left")),
        "reroll_cost": js(cr.get("reroll_cost")), "blind": boss,
        "blind_on_deck": js(g.get("blind_on_deck")), "blind_states": js(rr.get("blind_states")),
        "blind_choices": js(rr.get("blind_choices")), "blind_tags": js(rr.get("blind_tags")),
        "voucher": js(cr.get("voucher")),
        "hand": area("hand"), "deck": area("deck"), "discard": area("discard"), "jokers": area("jokers"),
        "consumables": area("consumeables"), "shop_jokers": area("shop_jokers"),
        "shop_vouchers": area("shop_vouchers"), "shop_booster": area("shop_booster"),
        "pack_cards": area("pack_cards"), "pack_choices": js(g.get("pack_choices")),
    }));
    part(json!({
        "joker_limit": cfg("jokers", "card_limit"), "consumable_limit": cfg("consumeables", "card_limit"),
        "hand_limit": cfg("hand", "card_limit"), "hands": hands, "rng": rng,
        "won": or(g, "won", false), "skips": js(g.get("skips")), "free_rerolls": or(cr, "free_rerolls", 0),
        "rr_hands": js(rr.get("hands")), "rr_discards": js(rr.get("discards")), "rr_reroll_cost": js(rr.get("reroll_cost")),
        "interest_cap": js(g.get("interest_cap")), "interest_amount": js(g.get("interest_amount")),
        "discount_percent": js(g.get("discount_percent")), "bankrupt_at": js(g.get("bankrupt_at")),
        "probabilities": js(g.get("probabilities").get("normal")), "shop_joker_max": js(g.get("shop").get("joker_max")),
        "tarot_rate": js(g.get("tarot_rate")), "planet_rate": js(g.get("planet_rate")), "edition_rate": js(g.get("edition_rate")),
        "playing_card_rate": js(g.get("playing_card_rate")), "spectral_rate": js(g.get("spectral_rate")),
        "last_hand_played": js(g.get("last_hand_played")), "last_tarot_planet": js(g.get("last_tarot_planet")),
    }));
    part(json!({
        "most_played": js(cr.get("most_played_poker_hand")), "round_dollars": js(round_dollars),
        "idol": {"rank": js(cr.get("idol_card").get("id")), "suit": js(cr.get("idol_card").get("suit"))},
        "mail": js(cr.get("mail_card").get("id")), "ancient": js(cr.get("ancient_card").get("suit")),
        "castle": js(cr.get("castle_card").get("suit")),
        "hands_played": js(g.get("hands_played")), "hands_played_round": js(cr.get("hands_played")),
        "discards_used": js(cr.get("discards_used")), "unused_discards": js(g.get("unused_discards")),
        "ecto_minus": js(g.get("ecto_minus")), "gros_michel_extinct": or(g.get("pool_flags"), "gros_michel_extinct", false),
        "boss_rerolled": or(rr, "boss_rerolled", false), "starting_deck_size": js(g.get("starting_deck_size")),
        "sort_mode": cfg("hand", "sort"), "pack_size": or(g, "pack_size", 0),
        "used_jokers": keys_of(g.get("used_jokers")), "used_vouchers": keys_of(g.get("used_vouchers")),
        "tag_info": tags,
    }));
    // What a simulator needs beyond that (sim_state in state.lua)
    part(json!({
        "back": js(d.get("BACK").get("key")), "stake": js(g.get("stake")), "win_ante": js(g.get("win_ante")),
        "sort_id": last_id, "win_notified": or(g, "win_notified", false),
        "dollar_buffer": js(g.get("dollar_buffer")), "rental_rate": js(g.get("rental_rate")),
        "perishable_rounds": js(g.get("perishable_rounds")), "joker_rate": js(g.get("joker_rate")),
        "joker_buffer": or(g, "joker_buffer", 0), "consumeable_buffer": or(g, "consumeable_buffer", 0),
        "consumeable_usage_total": js(g.get("consumeable_usage_total")), "planets_used": planets,
        "shop_open": state == "SHOP", "shop_free": or(g, "shop_free", false), "shop_d6ed": or(g, "shop_d6ed", false),
        "first_shop_buffoon": or(g, "first_shop_buffoon", false),
    }));
    part(json!({
        "reroll_cost_increase": or(cr, "reroll_cost_increase", 0),
        "temp_reroll_cost": js(rr.get("temp_reroll_cost")), "temp_handsize": js(rr.get("temp_handsize")),
        "round_bonus": pick(g.get("round_bonus"), &["next_hands", "discards"]),
        "used_packs": used_packs, "facing_blind": or(g, "facing_blind", false),
        "last_blind_boss": g.get("last_blind").get("boss").truthy(), "bosses_used": js(g.get("bosses_used")),
        "blind_selected": js(rr.get("blind").get("name")), "orbital_choices": orbital,
        "idol_card": pick(cr.get("idol_card"), &["rank", "suit", "id"]),
        "mail_card": pick(cr.get("mail_card"), &["rank", "id"]),
        "hand_real_limit": cfg("hand", "real_card_limit"), "joker_real_limit": cfg("jokers", "real_card_limit"),
        "consumable_real_limit": cfg("consumeables", "real_card_limit"),
    }));
    if let Some(pack) = g.get("PACK_INTERRUPT").int().and_then(state_name) {
        s.insert("pack_interrupt".into(), pack.into());
    }
    Some(J::Object(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_hash_is_a_fraction() {
        let h = pseudohash("TESTSEED");
        assert!((0.0..1.0).contains(&h));
    }
}
