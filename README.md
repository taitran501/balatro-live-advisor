# Balatro Live Advisor

A Windows app that reads the **Balatro** run you are playing and tells you what to do next: which
cards to play or discard, how to order your jokers, what to buy in the shop, whether to skip a
blind. The advice sits in a small always-on-top window over the game.

This is a fork of [Timo425/balatro-advisor](https://github.com/Timo425/balatro-advisor) (MIT),
which does the hard part: the scoring engine and the simulations. This fork turns it into a
one-click app and makes it faster and lighter to run beside the game.

![The advisor in a shop at Ante 4: the blinds ahead, the jokers' shares, the shop's options ranked against the boss, and the jokers worth finding](docs/images/advisor-shop.png)

*The full view, in English (screenshot from the original project).*

## What it tells you

- **In a blind**: the best play or discard for your hand, with your chance to win the blind.
- **In a shop or an open pack**: everything you can buy, sell or pick, ranked by what it does for
  the run, with the money each leaves you. Free items are pointed out.
- **At a blind select**: play or skip, with every skip tag valued.
- **Consumables you hold**: use now (and on which cards), or keep until when.
- **Your build**: the hand type your jokers favour, what to look for, and what is worth changing
  direction for.
- **Details** (one click): all the numbers behind it, and the language switch (English, Vietnamese).

## What this fork adds

- `balatro-live-advisor.exe`: opens the window by itself, no terminal, and exits when you close it.
- A small view that shows only the next decision.
- Interface translations (Vietnamese so far, `crates/cli/src/vi.js`). Card names come from your own
  install, so they match a localised game.
- Values for skip tags the original left out (edition tags, Top-up, Orbital, D6, Coupon and more).
- Less waiting and less CPU, see [Speed](#speed).
- Every build and test runs on GitHub Actions.

## Install

**Download**: open the latest successful run under
[Actions](https://github.com/taitran501/balatro-live-advisor/actions/workflows/build.yml), and get the
`balatro-live-advisor` artifact (GitHub asks you to sign in). It needs a CPU with AVX2 (most PCs since 2013).

**Or build it** with [Rust](https://rustup.rs) and the MSVC C++ build tools:

```powershell
git clone https://github.com/taitran501/balatro-live-advisor
cd balatro-live-advisor
cargo build --release
```

Then run `target\release\balatro-live-advisor.exe`, or make a desktop shortcut to it:

```powershell
powershell -ExecutionPolicy Bypass -File tools\create-shortcut.ps1
```

Start the app, then play as usual.

### Optional: live updates

The game only saves at checkpoints (each hand or discard, entering or rerolling a shop, a blind
select). Purchases and the cards in an opened pack show up late or not at all. The included
`advisor-live` mod writes the run's state twice a second instead:

1. Download [Lovely](https://github.com/ethangreen-dev/lovely-injector/releases) and copy its
   DLL (`winmm.dll` at the time of writing) into the game's folder.
2. Copy `mod/advisor-live` into `%APPDATA%\Balatro\Mods\`.
3. Restart the game.

To remove it, delete that DLL. The mod only writes out the run; it does not change gameplay.

## How it works

1. It reads your run from the game's save (or the mod's file): deck, jokers, hand levels, money,
   shop, blinds.
2. For each choice, it builds the run you would have after it, and plays the coming blinds many
   times with shuffled decks. Scoring is a port of the game's own code, with all 150 jokers.
3. Every choice is played on the **same shuffles**, so the difference between two choices is the
   choice, not luck.
4. It combines the chance to survive this ante, the strength at the next ante's boss and a
   projection to Ante 8 into one ranking.

Win chances come from simulations with a simple playing policy, not perfect play. Long-range
values are estimates, and are labelled so.

## Speed

Nearly all the time goes into simulated rounds, so the fork plays fewer of them, and plays them
earlier, where that does not change the advice:

- **The next shop is worked out before it opens.** While your last hand scores and pays out, the app
  already knows your deck, jokers, hand levels, blinds and vouchers. It plays the rounds the shop
  will need then, and only what is on sale is left when you get there.
- **It predicts what the last hand changes**, such as Obelisk growing or Popcorn shrinking, so that
  work still fits when the shop opens.
- **No round is played twice.** The same board, deck and shuffle always give the same round, so
  results are kept in memory (about 70 MB at most).
- **A first ranking shows early**, marked as provisional, and the full one replaces it.
- **Fewer rounds for what only counts as an average**, such as the ~150 jokers a later shop
  could offer.
- **Only what is on screen.** The small view skips the tables that only Details shows.

Time to the full answer in a shop, on a laptop i5-12500H with 6 of its 16 threads and other programs
running:

| Shop | Not prepared | Prepared during the last hand | Simulation work left |
| --- | --- | --- | --- |
| Ante 5, round 9 | 11.6 s | 3.3 s | −88% |
| Ante 5, round 10 | 10.0 s | 1.7 s | −94% |
| Ante 6, round 12 | 14.1 s | 3.5 s | −91% |
| Ante 7, round 15 | 15.9 s | 7.7 s | −82% |
| Ante 6, round 13 | 12.1 s | 11.4 s | −21% |

Not every shop gains (the last row). The one after a boss gains least, since the next boss is not
known until the round is over. Preparing takes 10–20 s, and
moving on sooner keeps what was finished. In all the shops compared, every option had the same rank
and value with and without preparation.

The app runs below the game's priority, on at most half of the CPU's threads (about a third in a
shop), and idles when nothing changes.

## Network mode (optional)

Instead of simulating, the app can ask a trained network for one move:
[AnteZero](https://github.com/namecallfilter/antezero)'s released model, run inside the app. A
choice takes a few tens of milliseconds of one core, and the app uses about 40 MB of memory. The
small view then shows only that move, and nothing is simulated.

The weights are not in this repo. Export them once from the AnteZero v0.2.0 checkpoint (needs
PyTorch), then start the app again:

```powershell
python tools/export_weights.py antezero-v0.2.0.pt "$env:USERPROFILE\.local\share\balatro-advisor\net.bin"
```

Delete `net.bin` to go back to the simulating advisor. The network was trained on its own simulator
and never skips a blind; it has not been shown to play better than the simulating advisor. One
rule is added by hand: Hex and Ankh are never sold while you own no joker, and the view says to
keep them.

## Privacy

The app only reads the game's files. It keeps its history and logs on your PC
(`%USERPROFILE%\.local\share\balatro-advisor`), and its page is served to your own machine only
(`127.0.0.1:7777`).

## Command line and development

`balatro-advisor.exe` is the original command-line tool:

```powershell
balatro-advisor analyze            # the full analysis as JSON
balatro-advisor state --json       # the parsed run
balatro-advisor score "KS KH:glass 5D:stone" --held "KD:steel"
balatro-advisor whatif --sell misprint --add cavendish
```

- [docs/development.md](docs/development.md): building, tests, the parity check against the game's code, the bot
- [docs/design.md](docs/design.md): how the advice decides
- `crates/core`: engine, simulation and advice · `crates/cli`: the app, its page and the command line

The docs come from the original project, and some parts describe its own setup.

## Credits

Original project by [Timo425](https://github.com/Timo425/balatro-advisor). Written largely with AI
coding agents. Not affiliated with LocalThunk or Playstack; Balatro is © LocalThunk. The repo ships
no game code or art. MIT licensed, see [LICENSE](LICENSE).

The network mode uses the model and simulator of
[AnteZero](https://github.com/namecallfilter/antezero) (MIT).
