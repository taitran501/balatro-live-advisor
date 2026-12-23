# Balatro advisor, Vietnamese edition

A Windows app that reads the **Balatro** run you are playing and tells you what to do next: which
cards to play or discard, how to order your jokers, what to buy in the shop, whether to skip a
blind. The advice sits in a small always-on-top window over the game, in Vietnamese or English.

This is a fork of [Timo425/balatro-advisor](https://github.com/Timo425/balatro-advisor) (MIT),
which does the hard part: the scoring engine and the simulations. This fork turns it into a
one-click app for players of the Vietnamese-localised game, and makes it lighter to run beside it.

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
- **Details** (one click): all the numbers behind it, and an English / Tiếng Việt switch.

## What this fork adds

- `balatro-tro-ly.exe`: opens the window by itself, no terminal, and exits when you close it.
- A small view that shows only the next decision.
- A Vietnamese interface. Card names come from your own install, so they match a localised game.
- Values for skip tags the original left out (edition tags, Top-up, Orbital, D6, Coupon and more).
- Less waiting and less CPU, see [Speed](#speed).
- Every build and test runs on GitHub Actions.

## Install

**Download**: open the latest successful run under
[Actions](https://github.com/taitran501/balatro-tro-ly/actions/workflows/build.yml), and get the
`balatro-tro-ly` artifact (GitHub asks you to sign in). It needs a CPU with AVX2 (most PCs since 2013).

**Or build it** with [Rust](https://rustup.rs) and the MSVC C++ build tools:

```powershell
git clone https://github.com/taitran501/balatro-tro-ly
cd balatro-tro-ly
cargo build --release
```

Then run `target\release\balatro-tro-ly.exe`, or make a desktop shortcut to it:

```powershell
powershell -ExecutionPolicy Bypass -File tools\tao-shortcut.ps1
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

Nearly all the time goes into simulated rounds, so the fork plays fewer of them where that does not
change the advice:

- **No round is played twice.** The same board, deck and shuffle always give the same round, and
  15–19% of a shop's simulation work was repeats, so results are kept in memory.
- **Fewer rounds for what only counts as an average**, such as the ~150 jokers a later shop
  could offer.
- **Only what is on screen.** The small view skips the tables that only Details shows.

Time to the full answer in a shop, on a laptop i5-12500H with 6 of its 16 threads:

| Shop | Previous build | Now | Simulation work |
| --- | --- | --- | --- |
| Ante 3 | 5.3 s | 4.0 s | −26% |
| Ante 5 | 8.2 s | 6.6 s | −32% |
| Ante 6, round 12 | 9.8 s | 7.6 s | −30% |
| Ante 6, round 13 | 9.4 s | 7.3 s | −35% |

Compared on 8 shops from one real run, every option kept its rank and its value moved by less than
0.01. Going further (200 main rounds instead of 300) reordered options in 3 of 4 shops, so it stays
at 300. Times grow when the laptop is hot and lowers its clock.

The app runs below the game's priority, on at most half of the CPU's threads (about a third in a
shop), and idles when nothing changes.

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
- [HUONG-DAN.md](HUONG-DAN.md): hướng dẫn tiếng Việt (user guide in Vietnamese)

The docs come from the original project, and some parts describe its own setup.

## Credits

Original project by [Timo425](https://github.com/Timo425/balatro-advisor). Written largely with AI
coding agents. Not affiliated with LocalThunk or Playstack; Balatro is © LocalThunk. The repo ships
no game code or art. MIT licensed, see [LICENSE](LICENSE).
