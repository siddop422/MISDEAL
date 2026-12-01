# MISDEAL

**MISDEAL** is an original offline pixel-art poker roguelike. Build a scoring engine with Jokers, survive escalating Antes, and beat the rival computer player **THE HOUSEBOT** to each blind target.

## Game loop

- Every Ante contains a Small Blind, Big Blind, and Boss Blind.
- Select up to five cards from your eight-card hand and play poker combinations.
- Chips × Multiplier = score. Jokers add permanent scoring effects for the run.
- Clear the blind before THE HOUSEBOT does. The rival chooses the highest-scoring five-card combination from its own hand and gets more dangerous as the Antes rise.
- Spend cash between blinds on Jokers, rerolls, or Card Counting upgrades.
- Beat all eight Antes to win the run.

## New mechanics

- **Fever:** each played hand charges one of three lights. Press **F** when full to arm a double-score hand.
- **Card Counting:** buy up to three permanent +1 Mult upgrades in the shop. The price rises with each upgrade.
- **Housebot race:** every played hand triggers the rival's own best-five-card turn. The first to the blind target wins.
- **Boss modifiers:** each boss blind changes a rule, so the same hand is not always the best move.

## Features

- Original bitmap 5×7 pixel font and crisp block-built card artwork.
- Custom pixel-art dealer mascot, patterned card backs, poker chips, animated menu cards, and neon felt table.
- Eight Jokers with different scoring effects.
- Five rotating Boss Blind rules.
- Head-to-head rival AI with its own deck, draw pile, discard pile, hands, score, and turn history.
- Camera-aware mouse picking for cards and buttons, including letterboxed/resized windows.
- Keyboard and mouse controls; no external assets or runtime network connection.

## Controls

- Mouse: select cards and use buttons.
- 1–8: toggle cards in your hand.
- Space / Enter: play selected cards.
- Backspace: discard selected cards.
- R: sort your hand.
- F: activate Fever when all three charges are ready.
- Esc: pause during a blind.

## Build from source

Install Rust, then run:

```sh
cargo run --release
```

## Windows build

GitHub Actions builds a 64-bit Windows executable on pushes to `main`. It uploads the EXE and ZIP as workflow artifacts. Releases are published to the GitHub Releases page.

## Credits

Original game design, code-generated pixel art, and implementation: Sidd / MISDEAL.

MISDEAL is an independent poker roguelike inspired by the broader poker-roguelike genre. It is not affiliated with or a copy of Balatro.
