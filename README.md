# Meteor Run

Meteor Run is a small 2D arcade game written in Rust with `bracket-lib`. Steer your ship through falling meteors and score a point for each one you dodge. Meteors fall faster and appear more often as your score rises. Your best score is tracked while the game is open.

All game code lives in [`src/main.rs`](src/main.rs).

## Run locally

Install Rust and Cargo with support for the 2024 edition. On Ubuntu 22.04, install the native build dependencies from a desktop terminal:

```bash
sudo apt install pkg-config libexpat1-dev libfreetype-dev libfontconfig1-dev
```

Clone and run the game:

```bash
git clone https://github.com/sruti0435/meteor_run.git
cd meteor_run
cargo run
```

If the game stalls while opening on Wayland and your desktop provides XWayland, try:

```bash
WINIT_UNIX_BACKEND=x11 cargo run
```

## Controls

| Key | Action |
| --- | --- |
| Space | Start or retry |
| Left / Right or A / D | Steer |
| Esc | Quit |

## Artwork

- Ship by Puru32, CC0. [Pixel Space Ship](https://opengameart.org/content/pixel-space-ship)
- Brown and gray meteors by Kenney, CC0. [Space Shooter Redux](https://lpc.opengameart.org/content/space-shooter-redux)
