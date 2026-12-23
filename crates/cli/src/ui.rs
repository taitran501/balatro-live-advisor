//! `balatro-advisor ui`: a local page that re-analyses the run whenever the game saves.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use anyhow::Result;
use balatro_advisor::advise::{self, Options};
use balatro_advisor::data::GameData;
use balatro_advisor::progress::{self, Progress};
use balatro_advisor::{gold, save};

const PAGE: &str = include_str!("ui.html");
/// Shows the page in Vietnamese, with the game's own names (`/api/names`)
const VI: &str = include_str!("vi.js");

/// The app (`run`'s `exit_unwatched`) ends itself this long after its window closed, or after
/// the last time any page asked for the analysis: a hidden window asks rarely, a sleeping one
/// not at all, so the second one is long.
const EXIT_CLOSED_S: u32 = 20;
const EXIT_UNSEEN_S: u32 = 3 * 3600;

/// How often the save is looked at (its time only: a new one shows within this and the time it
/// takes to settle)
const SAVE_POLL: Duration = Duration::from_millis(100);

/// The time limit a blind's quick pass answers by (`ui --deadline`), when none is given: the
/// owner's call (2026-11-23: "go with 30s"; 97% of the quick passes in a blind logged
/// 2026-10-09..11-13 ended within it). Only the quick pass has one: it's a state's first answer
/// in a blind. A shop's or an open pack's first answer is its first ranking, shown within seconds
/// (`advise::FirstSink`), and a full pass only adds to an answer on screen, so it runs on until a
/// newer state stops it (Best play decided there replaces the quick pass's)
#[allow(dead_code)] // the app has its own
pub const DEFAULT_DEADLINE_S: Option<f64> = Some(30.0);

#[derive(Default)]
struct Shared {
    version: u64,
    /// JSON body served at /api/analysis
    body: String,
    busy: bool,
    /// `body` is for a state the game has left (or a plan since changed): its answer is being worked out
    outdated: bool,
    /// The analysis running, and since when
    running: Option<(Progress, Instant)>,
    /// Shop options ticked "as if bought" (labels), and a counter that changes with them
    plan: Vec<String>,
    plan_version: u64,
    /// Whether the page shows the details (`/api/window`): the small view needs no more of a hand
    /// than its quick pass
    details: bool,
    /// The time limit a blind's quick pass answers by (`ui --deadline`, `DEFAULT_DEADLINE_S`)
    deadline: Option<Duration>,
}

pub fn run(save_dir: PathBuf, profile: u8, port: u16, open: bool, deadline: Option<Duration>, exit_unwatched: bool) -> Result<()> {
    lower_priority();
    // Seconds left before the app ends itself: counted down each second, not read off a clock,
    // so a computer waking from sleep doesn't find them all gone
    let left = Arc::new(AtomicU32::new(EXIT_UNSEEN_S));
    if exit_unwatched {
        let left = left.clone();
        std::thread::spawn(move || {
            while left.load(Ordering::Relaxed) > 0 {
                std::thread::sleep(Duration::from_secs(1));
                let _ = left.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |s| s.checked_sub(1));
            }
            std::process::exit(0);
        });
    }
    let (second, only) = second_opinion(save_dir.clone(), profile);
    let shared = Arc::new(Mutex::new(Shared { body: r#"{"status":"starting"}"#.into(), deadline, ..Default::default() }));

    let beat_dir = save_dir.clone();
    // Hands log: each state kept in the history goes to a thread of its own, which pairs it with
    // the one before and logs the hand played between them (`handlog`), off the analysis' path
    let hands = balatro_advisor::calibration::default_dir().map(|dir| {
        let (tx, rx) = std::sync::mpsc::channel::<PathBuf>();
        std::thread::spawn(move || {
            let mut logger = balatro_advisor::handlog::Logger::default();
            for kept in rx {
                logger.observe(&kept, &dir, GameData::bundled());
            }
        });
        tx
    });
    // Watcher: poll the save's mtime; re-analyse after it settles (the game writes several times).
    // With the other adviser alone (`only`) nothing is analysed here.
    if only {
        shared.lock().unwrap().body = r#"{"status":"net"}"#.into();
    } else {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let data = GameData::bundled();
            // Calibration log: predictions at blind start, and how each blind ended
            let mut tracker = balatro_advisor::calibration::default_dir().map(balatro_advisor::calibration::Tracker::new);
            let mut last: Option<(PathBuf, Option<SystemTime>)> = None;
            let mut last_fp: Option<String> = None;
            let mut last_plan = 0u64;
            // The real state's analysis, reused when only the plan changes
            let mut real: Option<(save::RunState, advise::Analysis, Option<gold::GoldReport>)> = None;
            // A hand answered by its quick pass alone: the full one runs once the page shows the details
            let mut owed = false;
            // The run a full analysis has finished on: its build is known (the outlook, which the
            // small view shows on through the run's hands)
            let mut known_run: Option<String> = None;
            // The build the outlook was last worked out for (`build_of`): the page keeps showing it
            let mut known_build: Option<String> = None;
            // The last shop's vouchers, with its run and ante: an ante's stay on offer until bought
            let mut on_offer: (String, i64, Vec<save::ItemCard>) = Default::default();
            let stamp = || {
                let p = save::run_path(&save_dir, profile);
                let m = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                (p, m)
            };
            // Whether the game has written a state other than `fp` since `seen` (settled; a
            // reordered hand is the same state): what makes an analysis running stale
            let newer = |mut seen: Option<SystemTime>, fp: String| {
                move || {
                    let (p, m) = stamp();
                    if m == seen {
                        return false;
                    }
                    std::thread::sleep(Duration::from_millis(150));
                    if stamp().1 != m {
                        return false;
                    }
                    seen = m;
                    save::load(&p, data).map_or(true, |r| fingerprint(&r) != fp)
                }
            };
            let plan_changed_from = |v: u64| {
                let shared = shared.clone();
                move || shared.lock().unwrap().plan_version != v
            };
            loop {
                let m = Some(stamp());
                let (plan, plan_v, details) = {
                    let s = shared.lock().unwrap();
                    (s.plan.clone(), s.plan_version, s.details)
                };
                let due = owed && details;
                if m == last && plan_v != last_plan && !due {
                    last_plan = plan_v;
                    // (a hand's quick answer has no options to tick)
                    if real.is_none() {
                        shared.lock().unwrap().busy = false;
                    }
                    if let Some((r, a, g)) = &real {
                        shared.lock().unwrap().busy = true;
                        let mut stale = (newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default()), plan_changed_from(plan_v));
                        let body = planned_body(r, a, g.as_ref(), data, &plan, &shared, move || stale.0() || stale.1());
                        let mut s = shared.lock().unwrap();
                        if let Some(body) = body {
                            s.body = body;
                            s.outdated = s.plan_version != plan_v;
                            s.version += 1;
                        }
                        s.busy = false;
                    }
                    continue;
                }
                if m != last || due {
                    std::thread::sleep(Duration::from_millis(150));
                    let settled = Some(stamp());
                    if settled != m {
                        continue;
                    }
                    last = m.clone();
                    let plan_changed = plan_v != last_plan;
                    last_plan = plan_v;
                    shared.lock().unwrap().busy = true;
                    let save_path = save::run_path(&save_dir, profile);
                    // Keep a copy of the state being analysed until it finishes: if the
                    // analysis ever hangs or panics, `last-analysed.jkr` holds the state that did it.
                    let keep = balatro_advisor::calibration::default_dir().map(|d| d.join("last-analysed.jkr"));
                    if let Some(k) = &keep {
                        let _ = std::fs::create_dir_all(k.parent().unwrap_or(k));
                        let _ = std::fs::copy(&save_path, k);
                    }
                    // Reordering your hand changes the file but not the run: skip those.
                    let loaded = save::load(&save_path, data);
                    // (its quick answer is on the page: straight on to the full one)
                    let mut answered = false;
                    if let Ok(r) = &loaded {
                        let fp = fingerprint(r);
                        answered = due && last_fp.as_deref() == Some(fp.as_str());
                        if last_fp.as_deref() == Some(fp.as_str()) && !plan_changed && !due {
                            shared.lock().unwrap().busy = false;
                            std::thread::sleep(SAVE_POLL);
                            continue;
                        }
                        if last_fp.as_deref() != Some(fp.as_str()) {
                            let kept = keep_history(&save_path, r);
                            if let (Some(kept), Some(tx)) = (kept, &hands) {
                                let _ = tx.send(kept);
                            }
                        }
                        last_fp = Some(fp);
                        shared.lock().unwrap().outdated = !answered;
                    }
                    owed = false;
                    let body = match loaded {
                        Ok(r) => {
                            let g = gold::load(&save_dir, profile, data).ok();
                            if let Some(shop) = &r.shop {
                                on_offer = (r.seed.clone(), r.ante, shop.vouchers.clone());
                            }
                            // In a blind, the quick pass first: what the play needs, in a second or
                            // two (`Options::quick`), shown while the full analysis works out the rest
                            // (the dig list, the outlook), which takes far longer, is often
                            // overtaken by your next play, and shows in the details alone: with the
                            // small view up it waits until you open them (`owed`). So it does before
                            // a boss there's nothing to choose about (`advise::only_to_play`)
                            let known = known_run.as_deref() == Some(r.seed.as_str());
                            // Nor is there anything to choose while a round won is paid out
                            let paid = r.screen == save::Screen::RoundEval;
                            let quick = r.screen.in_blind() || !details && (paid || known && advise::only_to_play(&r));
                            if quick && plan.is_empty() && !answered {
                                let stale = newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default());
                                pace(&r, true);
                                match stoppable(&shared, &r, "quick", stale, |p| advise::analyze(&r, data, g.as_ref(), &Options { progress: Some(p), quick: true, ..Default::default() })) {
                                    Ok(Some(a)) => {
                                        let mut s = shared.lock().unwrap();
                                        // (cut short by its time limit, the full pass may still find a
                                        // better play; and a run's first one finds its build)
                                        let settled = a.time_limit.is_none() && a.best_play.as_ref().is_none_or(|b| b.time_limit.is_none());
                                        let rest = !s.details && (paid || settled && known);
                                        s.body = answer(&r, &a, g.as_ref(), serde_json::json!({ "partial": true, "resting": rest }));
                                        s.outdated = false;
                                        s.version += 1;
                                        if rest {
                                            s.busy = false;
                                            drop(s);
                                            if let Some(k) = &keep {
                                                let _ = std::fs::remove_file(k);
                                            }
                                            if let Some(t) = tracker.as_mut() {
                                                t.observe(Some(&r), current_odds(&a));
                                            }
                                            (owed, real) = (true, None);
                                            // the shop after this round, while you play it out: its
                                            // rounds are then there when it opens
                                            let vouchers = if (&on_offer.0, on_offer.1) == (&r.seed, r.ante) { &on_offer.2[..] } else { &[] };
                                            let next = a.best_play.as_ref().filter(|b| b.action == "play").map_or(&[][..], |b| &b.indices);
                                            // (only as the round is won: after any other hand the
                                            // next one changes what that shop finds)
                                            let ending = paid || balatro_advisor::ahead::wins(&r, data, next);
                                            if let Some(shop) = ending.then(|| balatro_advisor::ahead::shop_after(&r, data, next, vouchers)).flatten() {
                                                let mut stale = newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default());
                                                let opened = || shared.lock().unwrap().details;
                                                pace(&r, false);
                                                advise::answer_sooner(true);
                                                let _ = stoppable(&shared, &shop, AHEAD, move || opened() || stale(), |p| {
                                                    advise::analyze(&shop, data, g.as_ref(), &Options { progress: Some(p), brief: true, outlook: false, ..Default::default() })
                                                });
                                            }
                                            continue;
                                        }
                                    }
                                    Ok(None) => {
                                        if let Some(k) = &keep {
                                            let _ = std::fs::remove_file(k);
                                        }
                                        last_fp = None;
                                        continue;
                                    }
                                    // the full analysis tries again, and says so if it crashes too
                                    Err(_) => {}
                                }
                            }
                            let stale = newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default());
                            // In a shop or an open pack, the first ranking is shown as soon as the
                            // analysis has it (`advise::FirstSink`: the options whose numbers are
                            // final once the joker pool is screened), the full analysis replacing it
                            let first = (!r.screen.in_blind() && plan.is_empty() && !answered).then(|| {
                                let (shared, g, r) = (shared.clone(), g.clone(), r.clone());
                                advise::FirstSink(Arc::new(move |a| {
                                    let mut s = shared.lock().unwrap();
                                    s.body = answer(&r, &a, g.as_ref(), serde_json::json!({ "partial": true, "first": true }));
                                    s.outdated = false;
                                    s.version += 1;
                                }))
                            });
                            pace(&r, false);
                            // With the small view up, only what it decides on (`Options::brief`);
                            // opening the details works out the rest (`owed`)
                            let brief = !details && plan.is_empty();
                            let build = build_of(&r);
                            let outlook = !brief || known_build.as_ref() != Some(&build);
                            let analysed = stoppable(&shared, &r, if brief { "brief" } else { "full" }, stale, |p| {
                                advise::analyze(&r, data, g.as_ref(), &Options { progress: Some(p), first, brief, outlook, ..Default::default() })
                            });
                            match analysed {
                                Ok(Some(a)) => {
                                    if let Some(k) = &keep {
                                        let _ = std::fs::remove_file(k);
                                    }
                                    if let Some(t) = tracker.as_mut() {
                                        t.observe(Some(&r), current_odds(&a));
                                    }
                                    known_run = Some(r.seed.clone());
                                    known_build = Some(build);
                                    owed = brief;
                                    // Ticked options bought for real, or no longer on offer, drop out
                                    let plan: Vec<String> = plan.into_iter().filter(|l| a.options.iter().any(|o| &o.label == l)).collect();
                                    {
                                        let mut s = shared.lock().unwrap();
                                        if s.plan_version == plan_v {
                                            s.plan = plan.clone();
                                        }
                                    }
                                    let mut stale = (newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default()), plan_changed_from(plan_v));
                                    let body = planned_body(&r, &a, g.as_ref(), data, &plan, &shared, move || stale.0() || stale.1());
                                    real = Some((r.clone(), a, g));
                                    // a plan stopped by a newer state or plan: the next turn of the
                                    // loop works that one out
                                    let Some(body) = body else { continue };
                                    body
                                }
                                // The game wrote a newer state: analyse that one (the page
                                // keeps the last analysis until then)
                                Ok(None) => {
                                    if let Some(k) = &keep {
                                        let _ = std::fs::remove_file(k);
                                    }
                                    last_fp = None;
                                    continue;
                                }
                                Err(_) => serde_json::json!({
                                    "status": "error",
                                    "message": format!("the analysis crashed on this state (a copy is kept as {})", keep.as_ref().map_or(String::new(), |k| k.display().to_string())),
                                })
                                .to_string(),
                            }
                        }
                        Err(e) => {
                            if let (Some(t), balatro_advisor::Error::NoRun(_)) = (tracker.as_mut(), &e) {
                                t.observe(None, None);
                            }
                            let g = gold::load(&save_dir, profile, data).ok();
                            serde_json::json!({ "status": "no_run", "message": e.to_string(), "gold": g }).to_string()
                        }
                    };
                    let mut s = shared.lock().unwrap();
                    s.body = body;
                    s.outdated = s.plan_version != plan_v;
                    s.version += 1;
                    s.busy = false;
                }
                std::thread::sleep(SAVE_POLL);
            }
        });
    }

    // Changes on every start, so an open page can tell it's talking to a new build and reload
    let boot = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let addr = format!("127.0.0.1:{port}");
    let server = tiny_http::Server::http(&addr).map_err(|e| anyhow::anyhow!("can't listen on {addr}: {e}"))?;
    let url = format!("http://{addr}/");
    println!("Balatro advisor running at {url} (Ctrl+C to stop). It updates whenever the game saves.");
    if open {
        open_window(&url);
    }
    // The game's "high contrast cards" setting picks its suit palette; its settings are read again
    // only when they change (the page asks several times a second)
    let settings = beat_dir.join("settings.jkr");
    let mut contrast: (Option<SystemTime>, bool) = (None, false);
    for mut req in server.incoming_requests() {
        let (path, have) = req.url().split_once('?').map_or((req.url(), ""), |(p, q)| (p, q));
        let (path, have) = (path.to_string(), have.strip_prefix("have=").unwrap_or("").to_string());
        let resp = match path.as_str() {
            // The ticked "as if bought" options: a JSON list of option labels
            "/api/plan" => {
                let mut body = String::new();
                let _ = std::io::Read::read_to_string(req.as_reader(), &mut body);
                match serde_json::from_str::<Vec<String>>(&body) {
                    Ok(plan) => {
                        let mut s = shared.lock().unwrap();
                        s.plan = plan;
                        s.plan_version += 1;
                        s.busy = true;
                        s.outdated = true;
                        tiny_http::Response::from_string("ok")
                    }
                    Err(e) => tiny_http::Response::from_string(format!("bad plan: {e}")).with_status_code(400),
                }
            }
            // Which view the page shows: its window's size, and whether it stays above the game
            "/api/window" => {
                let mut view = String::new();
                let _ = std::io::Read::read_to_string(req.as_reader(), &mut view);
                shared.lock().unwrap().details = view != "small";
                // Only the window this server opened is its to place, not another copy's of the same title.
                if open {
                    place_window(view == "small");
                }
                tiny_http::Response::from_string("ok")
            }
            // "Let it finish": the pass running goes on past its time limit
            "/api/more" => {
                if let Some((p, _)) = &shared.lock().unwrap().running {
                    p.lift_deadline();
                }
                tiny_http::Response::from_string("ok")
            }
            "/" => tiny_http::Response::from_string(PAGE)
                .with_header(header("Content-Type", "text/html; charset=utf-8")),
            "/vi.js" => tiny_http::Response::from_string(VI)
                .with_header(header("Content-Type", "text/javascript; charset=utf-8")),
            // What the game calls everything, from the player's own install
            "/api/names" => {
                let t = balatro_advisor::describe::texts();
                let body = serde_json::json!({
                    "names": t.map(|t| t.names()).unwrap_or_default(),
                    "bosses": t.map(|t| t.boss_effects()).unwrap_or_default(),
                });
                tiny_http::Response::from_string(body.to_string()).with_header(header("Content-Type", "application/json"))
            }
            // The page closed (or reloads: then it asks again at once)
            "/api/bye" => {
                left.store(EXIT_CLOSED_S, Ordering::Relaxed);
                tiny_http::Response::from_string("ok")
            }
            "/api/analysis" => {
                left.store(EXIT_UNSEEN_S, Ordering::Relaxed);
                let s = shared.lock().unwrap();
                // Heartbeat from the advisor-live mod: tells a running game from a closed or crashed one.
                let seen = std::fs::metadata(beat_dir.join(profile.to_string()).join("live.beat"))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok())
                    .map_or("null".to_string(), |d| d.as_secs().to_string());
                let changed = std::fs::metadata(&settings).and_then(|m| m.modified()).ok();
                if changed != contrast.0 {
                    contrast = (changed, balatro_advisor::jkr::read(&settings).ok().is_some_and(|v| v.get("colourblind_option").truthy()));
                }
                let high_contrast = contrast.1;
                // How far the analysis running has got: steps done of all, seconds so far
                let running = s.running.as_ref().map_or("null".to_string(), |(p, t)| {
                    let deadline = p.deadline().map_or("null".to_string(), |d| format!("{:.0}", d.as_secs_f64()));
                    format!(r#"{{"steps":{},"of":{},"secs":{},"deadline":{deadline}}}"#, p.steps_done(), progress::STEPS, t.elapsed().as_secs())
                });
                // (the answer itself only when the page hasn't got it yet)
                let data = if have == format!("{boot}-{}", s.version) { "null" } else { s.body.as_str() };
                let other = second.lock().unwrap().clone().unwrap_or_else(|| "null".to_string());
                let body = format!(
                    r#"{{"second":{other},"boot":"{boot}","version":{},"busy":{},"fresh":{},"running":{running},"game_seen_secs":{seen},"high_contrast":{high_contrast},"data":{}}}"#,
                    s.version, s.busy, !s.outdated, data
                );
                tiny_http::Response::from_string(body).with_header(header("Content-Type", "application/json"))
            }
            _ => tiny_http::Response::from_string("not found").with_status_code(404),
        };
        let _ = req.respond(resp);
    }
    Ok(())
}

/// Another program's move for the game's state, shown by the small view. It's named in
/// `second-opinion.json` (next to the calibration log): `{"command": [program, args...]}`. Given a
/// save's path per line, it answers each with a line of JSON. With `"only": true` its move is the
/// only advice: the engine here analyses nothing, so it costs the computer almost nothing. Returns
/// its latest answer, and whether it's the only one (never when it couldn't be started).
fn second_opinion(save_dir: PathBuf, profile: u8) -> (Arc<Mutex<Option<String>>>, bool) {
    let answer = Arc::new(Mutex::new(None));
    let none = (answer.clone(), false);
    let Some(dir) = balatro_advisor::calibration::default_dir() else { return none };
    let Some(config) = std::fs::read(dir.join("second-opinion.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else {
        return none;
    };
    let Some(command) = config.get("command").and_then(|c| serde_json::from_value::<Vec<String>>(c.clone()).ok()) else { return none };
    let only = config.get("only").and_then(|o| o.as_bool()).unwrap_or(false);
    let Some((program, args)) = command.split_first() else { return none };
    let mut run = std::process::Command::new(program);
    run.args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    // no console window of its own (CREATE_NO_WINDOW)
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut run, 0x0800_0000);
    let Ok(mut child) = run.spawn() else { return none };
    let (Some(mut to), Some(from)) = (child.stdin.take(), child.stdout.take()) else { return none };
    let shown = answer.clone();
    std::thread::spawn(move || {
        let mut from = std::io::BufReader::new(from);
        // (a copy, so the game can't rewrite it while it's read)
        let copy = dir.join("second-opinion.jkr");
        let mut last = None;
        loop {
            std::thread::sleep(SAVE_POLL);
            let path = save::run_path(&save_dir, profile);
            let now = (path.clone(), std::fs::metadata(&path).and_then(|m| m.modified()).ok());
            if last.as_ref() == Some(&now) {
                continue;
            }
            last = Some(now);
            *shown.lock().unwrap() = None;
            std::thread::sleep(Duration::from_millis(150));
            if std::fs::copy(&path, &copy).is_err() {
                continue;
            }
            // (the history the watcher would keep, when there's no watcher)
            if only {
                if let Ok(r) = save::load(&copy, GameData::bundled()) {
                    keep_history(&path, &r);
                }
            }
            let mut line = String::new();
            let asked = std::io::Write::write_all(&mut to, format!("{}\n", copy.display()).as_bytes()).is_ok();
            if !asked || std::io::BufRead::read_line(&mut from, &mut line).map_or(true, |n| n == 0) {
                break;
            }
            // (only JSON reaches the page)
            *shown.lock().unwrap() = serde_json::from_str::<serde_json::Value>(&line).ok().map(|v| v.to_string());
        }
        *shown.lock().unwrap() = Some(r#"{"error":"stopped"}"#.to_string());
        let _ = child.kill();
    });
    (answer, only)
}

/// The chance to win the blind being played, as the analysis has it (for the calibration log)
fn current_odds(a: &advise::Analysis) -> Option<f64> {
    a.blinds.iter().find(|b| b.state == "Current").and_then(|b| b.p_win)
}

/// What the style outlook is worked out from, near enough: the run, its ante and your jokers
fn build_of(r: &save::RunState) -> String {
    let jokers: Vec<&str> = r.jokers.iter().map(|j| j.key.as_str()).collect();
    format!("{}/{}/{}", r.seed, r.ante, jokers.join(","))
}

/// How much of the computer the next pass on `r` takes, the game running beside it: half its
/// threads for a hand's first answer, which you're waiting to play, a little over a third for a
/// shop, a quarter for the pass that goes over a hand again while you play on. A shop is valued on fewer rounds
/// (`advise::answer_sooner`), a hand never.
fn pace(r: &save::RunState, quick: bool) {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let blind = r.screen.in_blind();
    let share = if quick { threads / 2 } else if blind { threads / 4 } else { threads * 3 / 8 };
    progress::use_threads(share.max(2));
    advise::answer_sooner(!blind);
    // (the next look at the same shop, after a reroll or a purchase, plays only what is new)
    balatro_advisor::sim::remember_rounds(true);
}

/// What the page gets for an analysis: it, with what the small view says about the run beside it
/// (the consumables you hold: which to use, and when), and `more` (how far along it is, the plan)
fn answer(r: &save::RunState, a: &advise::Analysis, g: Option<&gold::GoldReport>, more: serde_json::Value) -> String {
    let data = GameData::bundled();
    let held: Vec<_> = r.consumables.iter().map(|c| serde_json::json!({ "key": c.key, "name": c.name, "set": c.set })).collect();
    let mut body = serde_json::json!({
        "status": "ok",
        "analysis": a,
        "gold": g,
        "run": {
            "seed": r.seed,
            "round": r.round,
            "free": free_items(r),
            "held": held,
            "slots": r.consumable_slots,
            "last_used": r.last_tarot_planet.as_deref().map(|k| data.name(k)),
            "observatory": r.vouchers.iter().any(|v| v == "v_observatory"),
        },
    });
    if let (Some(b), serde_json::Value::Object(m)) = (body.as_object_mut(), more) {
        b.extend(m);
    }
    body.to_string()
}

/// What the open shop gives for nothing (a Coupon or an edition tag, Astronomer): there's no
/// reason to leave any of it. `kind` "joker" with what it sells back for (none if it's eternal:
/// a coupon takes the price, not the sale, card.lua `Card:set_cost`), "pack" or "card" (a tarot,
/// planet or spectral card; a playing card isn't here: one more in the deck can hurt); only
/// those there's a slot for now, or that need none.
fn free_items(r: &save::RunState) -> Vec<serde_json::Value> {
    let Some(shop) = r.shop.as_ref() else { return vec![] };
    let joker_room = (r.jokers.len() as i64) < r.joker_slots;
    let card_room = (r.consumables.len() as i64) < r.consumable_slots;
    let negative = |j: &save::JokerCard| j.edition == Some(balatro_advisor::model::Edition::Negative);
    let jokers = shop.jokers.iter().filter(|j| j.cost == 0 && (joker_room || negative(j)));
    let packs = shop.boosters.iter().filter(|c| c.cost == 0);
    let cards = shop.other_cards.iter().filter(|c| c.cost == 0 && (c.set == "Planet" || card_room && matches!(c.set.as_str(), "Tarot" | "Spectral")));
    jokers
        .map(|j| serde_json::json!({ "kind": "joker", "key": j.key, "name": j.name, "sell": (!j.eternal).then_some(j.sell_value) }))
        .chain(packs.map(|c| serde_json::json!({ "kind": "pack", "key": c.key, "name": c.name })))
        .chain(cards.map(|c| serde_json::json!({ "kind": "card", "key": c.key, "name": c.name })))
        .collect()
}

/// The page's JSON for a state: the analysis as it is, or with the ticked options already
/// bought (the plan's notes say what was applied). None when that analysis went stale
/// (`stale`) and was stopped.
fn planned_body(
    r: &save::RunState,
    a: &advise::Analysis,
    g: Option<&gold::GoldReport>,
    data: &GameData,
    plan: &[String],
    shared: &Mutex<Shared>,
    stale: impl FnMut() -> bool + Send,
) -> Option<String> {
    if plan.is_empty() {
        return Some(answer(r, a, g, serde_json::json!({})));
    }
    let (state, notes) = balatro_advisor::plan::apply(r, a, data, plan);
    pace(&state, false);
    let planned = stoppable(shared, &state, "planned", stale, |p| advise::analyze(&state, data, g, &Options { progress: Some(p), ..Default::default() }));
    Some(match planned {
        Ok(Some(p)) => answer(&state, &p, g, serde_json::json!({ "plan": { "items": plan, "notes": notes } })),
        Ok(None) => return None,
        Err(_) => answer(r, a, g, serde_json::json!({ "plan": { "items": plan, "notes": ["the planned state crashed the analysis; showing the real one"] } })),
    })
}

/// The pass on the shop a round leads to, while it's played (`ahead::shop_after`)
const AHEAD: &str = "ahead";

/// Runs an analysis of `run` (`analyse`, given its `Progress`) while a watcher thread checks
/// every `SAVE_POLL` whether it went stale (`stale`: the game wrote another state, the plan
/// changed) and then stops it. `pass` names it in the log. `Ok(None)` when it was stopped, `Err` when it crashed. The page
/// shows how far it got (`Shared::running`); each one is logged (`log_timing`).
fn stoppable(
    shared: &Mutex<Shared>,
    run: &save::RunState,
    pass: &str,
    mut stale: impl FnMut() -> bool + Send,
    analyse: impl FnOnce(Progress) -> advise::Analysis,
) -> std::thread::Result<Option<advise::Analysis>> {
    let started = Instant::now();
    // the time limit: a blind's quick pass only (`DEFAULT_DEADLINE_S`)
    let p = Progress::with_deadline(shared.lock().unwrap().deadline.filter(|_| pass == "quick"));
    // (the page isn't waiting for a shop worked out ahead)
    if pass != AHEAD {
        shared.lock().unwrap().running = Some((p.clone(), Instant::now()));
    }
    let done = std::sync::atomic::AtomicBool::new(false);
    let out = std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(SAVE_POLL);
                if !done.load(std::sync::atomic::Ordering::Relaxed) && stale() {
                    p.stop();
                    return;
                }
            }
        });
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyse(p.clone())));
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        out
    });
    shared.lock().unwrap().running = None;
    let how = match &out {
        Ok(a) => Ok(a),
        Err(e) if progress::is_stopped(&**e) => Err("stopped"),
        Err(_) => Err("crashed"),
    };
    log_timing(run, pass, how, p.steps_done(), started.elapsed());
    match out {
        Ok(a) => Ok(Some(a)),
        Err(e) if progress::is_stopped(&*e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// How much `keep_history` keeps: the newest runs up to this many bytes in all (a run is a
/// few MB; a run restarted on Ante 1 a few KB, so restarts don't push real runs out), however
/// old: the history is the advice's evidence (the history check, fixtures, the timing set), so
/// a break from playing deletes none of it (an age limit would have, at the first state after it)
const HISTORY_BYTES: u64 = 500 << 20;

/// A copy of every state the page analyses (`history/<seed>/`, next to the calibration log,
/// never in the repo), named by time, ante, round and screen, so a moment can be found again
/// and replayed as a fixture after the game has moved on. The newest runs (by their newest
/// state) are kept up to `HISTORY_BYTES`; older ones are deleted. Returns the
/// copy's path.
fn keep_history(save: &std::path::Path, r: &save::RunState) -> Option<PathBuf> {
    let dir = balatro_advisor::calibration::default_dir()?.join("history");
    let seed: String = r.seed.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let run_dir = dir.join(if seed.is_empty() { "unknown".to_string() } else { seed });
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let kept = run_dir.join(format!("{now}-a{}-r{}-{:?}.jkr", r.ante, r.round, r.screen));
    if std::fs::create_dir_all(&run_dir).is_err() || std::fs::copy(save, &kept).is_err() {
        return None;
    }
    // the runs, newest first by their latest state (with their size); past the limits, the rest go
    let files = |p: &std::path::Path| std::fs::read_dir(p).ok().into_iter().flatten().filter_map(|e| e.ok()?.metadata().ok()).collect::<Vec<_>>();
    let mut runs: Vec<(Option<SystemTime>, u64, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .map(|p| {
            let f = files(&p);
            (f.iter().filter_map(|m| m.modified().ok()).max(), f.iter().map(|m| m.len()).sum(), p)
        })
        .collect();
    runs.sort_by_key(|r| std::cmp::Reverse(r.0));
    let mut total = 0;
    for (_, size, run) in runs {
        total += size;
        // the run just written is always kept
        if run != run_dir && total > HISTORY_BYTES {
            let _ = std::fs::remove_dir_all(run);
        }
    }
    Some(kept)
}

/// One line per analysis in `timings.jsonl` (next to the calibration log): when, which state
/// (ante, round, screen, cards in hand, jokers, consumables), which pass (`quick`: a blind's
/// first look; `full`; `planned`: with the ticked options bought),
/// how it ended ("done", "time limit": answered at it, "stopped", "crashed"), its total and each step's time (ms). For finding where real analyses spend
/// their time; nothing reads it back.
fn log_timing(run: &save::RunState, pass: &str, how: Result<&advise::Analysis, &str>, steps_done: usize, took: Duration) {
    let Some(dir) = balatro_advisor::calibration::default_dir() else { return };
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let line = serde_json::json!({
        "time": now,
        "seed": run.seed,
        "ante": run.ante,
        "round": run.round,
        "screen": format!("{:?}", run.screen),
        "hand": run.hand.len(),
        "jokers": run.jokers.len(),
        "consumables": run.consumables.len(),
        "planned": pass == "planned",
        "pass": pass,
        "ended": how.as_ref().map_or_else(|e| e.to_string(), |a| if a.time_limit.is_some() { "time limit" } else { "done" }.to_string()),
        "steps_done": steps_done,
        "total_ms": took.as_millis(),
        "steps_ms": how.ok().map(|a| a.steps_ms.clone()),
        "threads": std::thread::available_parallelism().map_or(0, |n| n.get()),
    });
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("timings.jsonl")) {
        let _ = std::io::Write::write_all(&mut f, format!("{line}\n").as_bytes());
    }
}

/// What the run is, as far as the advice goes: reordering your hand changes the file but not
/// this (unless a card is face down: then the order tells you something)
fn fingerprint(r: &save::RunState) -> String {
    let mut same = r.clone();
    if !same.hand.iter().any(|c| c.face_down) {
        same.hand.sort_by_key(|c| c.label());
    }
    same.snapshot.age_secs = None;
    same.snapshot.live = false;
    serde_json::to_string(&same).unwrap_or_default()
}

/// The analysis runs at a lower CPU priority (nice 10), so a long one doesn't slow the game or
/// anything else on the machine: it gets what they leave. Threads started after this inherit
/// it (Linux sets it per thread). On Windows the whole process runs below normal.
fn lower_priority() {
    #[cfg(unix)]
    // SAFETY: setpriority only reads its arguments
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 10);
    }
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn SetPriorityClass(process: *mut std::ffi::c_void, class: u32) -> i32;
            fn SetProcessInformation(process: *mut std::ffi::c_void, class: i32, info: *const PowerThrottling, size: u32) -> i32;
        }
        #[repr(C)]
        struct PowerThrottling {
            version: u32,
            control: u32,
            state: u32,
        }
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
        // SAFETY: a pseudo-handle to this process, which needs no closing
        unsafe {
            SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
            // Windows keeps a process without a window on the power-saving cores, even with the
            // fast ones idle, which doubles the time to an answer. Controlling execution speed (1)
            // with its state off asks it not to; the priority still lets the game go first
            const PROCESS_POWER_THROTTLING: i32 = 4;
            let off = PowerThrottling { version: 1, control: 1, state: 0 };
            SetProcessInformation(GetCurrentProcess(), PROCESS_POWER_THROTTLING, &off, std::mem::size_of::<PowerThrottling>() as u32);
        }
    }
}

#[cfg(windows)]
type Hwnd = *mut std::ffi::c_void;

/// The page's app window, by its title in either language. A browser tab isn't found by it.
#[cfg(windows)]
fn find_window() -> Option<Hwnd> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    }
    ["Trợ lý Balatro", "Balatro Advisor"].into_iter().find_map(|title| {
        let title: Vec<u16> = title.encode_utf16().chain([0]).collect();
        // SAFETY: the title is zero-terminated and outlives the call
        let window = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        (!window.is_null()).then_some(window)
    })
}

/// Brings the app window already open to the front; false if there's none.
#[cfg(windows)]
#[allow(dead_code)] // the app's
pub fn show_window() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindow(window: Hwnd, how: i32) -> i32;
        fn SetForegroundWindow(window: Hwnd) -> i32;
    }
    const RESTORE: i32 = 9;
    let Some(window) = find_window() else { return false };
    // SAFETY: a window gone since it was found only makes the calls fail
    unsafe {
        ShowWindow(window, RESTORE);
        SetForegroundWindow(window);
    }
    true
}

#[cfg(not(windows))]
#[allow(dead_code)]
pub fn show_window() -> bool {
    false
}

/// The page's app window: `small` keeps it above the game (which fills the screen, borderless);
/// with the details it's an ordinary one.
#[cfg(windows)]
fn place_window(small: bool) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowPos(window: Hwnd, after: Hwnd, x: i32, y: i32, width: i32, height: i32, flags: u32) -> i32;
    }
    const TOPMOST: isize = -1;
    const NOT_TOPMOST: isize = -2;
    const NO_MOVE_NO_ACTIVATE: u32 = 0x0002 | 0x0010;
    // The window takes the page's title a moment after the page sets it
    std::thread::spawn(move || {
        for _ in 0..20 {
            if let Some(window) = find_window() {
                let (after, w, h) = if small { (TOPMOST, 330, 235) } else { (NOT_TOPMOST, 1150, 800) };
                // SAFETY: a window gone since it was found only makes the call fail
                unsafe { SetWindowPos(window, after as Hwnd, 0, 0, w, h, NO_MOVE_NO_ACTIVATE) };
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

#[cfg(not(windows))]
fn place_window(_small: bool) {}

/// Whether an advisor already answers on `port`.
#[allow(dead_code)] // the app's
pub fn running(port: u16) -> bool {
    use std::io::{Read, Write};
    let Ok(mut s) = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(500)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let mut answer = Vec::new();
    let _ = s.write_all(format!("GET /api/analysis HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n").as_bytes());
    let _ = s.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).contains(r#"{"boot":"#)
}

/// A chromeless app window (Edge `--app`: it comes with Windows). `start` finds Edge through
/// App Paths, which a plain spawn doesn't search.
#[cfg(windows)]
pub fn open_window(url: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000; // no console flashing up from the windowless app
    let _ = std::process::Command::new("cmd")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["/C", "start", "", "msedge", &format!("--app={url}"), "--window-size=330,235"])
        .spawn();
}

/// A chromeless app window (Chrome/Chromium `--app`), else the default browser.
#[cfg(not(windows))]
pub fn open_window(url: &str) {
    for browser in ["google-chrome", "chromium", "chromium-browser", "brave-browser"] {
        let ok = std::process::Command::new(browser)
            .arg(format!("--app={url}"))
            .arg("--window-size=1150,1000")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok();
        if ok {
            return;
        }
    }
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn header(k: &str, v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("static header")
}
