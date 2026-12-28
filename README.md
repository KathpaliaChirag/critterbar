# CritterBar — a tiny pixel taskbar with someone living on it

Rust + raw Win32, for Windows 11. Written by **Claude** (Anthropic's AI) for Chirag to study;
the comments are a learning journal.

A character roams your desktop, hops from icon to icon, darts away when your pointer comes close
and dozes off when you step away. Nineteen worlds, one click apart.

## Tidebound: a sea on your desktop

A second program in this repo, and a small game rather than a bar. It runs beside
whatever taskbar you use, at the bottom of your desktop, underneath your windows.

![Tidebound](docs/tidebound.png)

- **Captain Marlo** hooks floating barrels for gold when you click them.
- **Bosun Ottilie** throws the anchor at the sea serpent. Three hits sends it away.
- **Old Fennick** casts a line where you click the water.
- Click the ship for a cheer. Right-click the ship to leave.

```
cargo run --release --bin tidebound
cargo run --release --bin tidebound -- --quit
```

The score is kept in `%APPDATA%\Tidebound\log.txt`. Crew, ship and serpent are
original. Code: rules and drawing in `src/voyage.rs`, window in `src/bin/tidebound.rs`.

## nineteen worlds

Click the half circle on the bar (right-click goes back). Each has its own character, bar and wallpaper.

![all wallpapers](docs/wallpapers.png)
![all bars](docs/bars.png)

All characters and pixels are original and drawn by code, in anime and block-world styles.
None is taken from a game or a show. The last three are an original sea-adventure crew.

## the one rule

> never leave someone without a taskbar.

## build and run

Needs [Rust](https://rustup.rs). With MinGW GCC instead of Visual Studio, use the
`stable-x86_64-pc-windows-gnu` toolchain.

    cargo build --release
    target\release\critterbar.exe              # beside your normal taskbar
    target\release\critterbar.exe --replace    # instead of it

| command | what it does |
|---|---|
| `--quit` | close the bar (same as the X button) |
| `--restore` | close the bar and bring the Windows taskbar back |
| `wallpaper [name]` | paint a wallpaper at your screen size into `%APPDATA%\CritterBar` |
| `wallpaper neon --set` | paint it and use it |
| `wallpaper --undo` | go back to the wallpaper you had before |
| `preview` | regenerate the pictures above into `docs/` |

Names for `wallpaper`: blockland, sakura, neon, ronin, starbound, witch, tidepool, frost, ember,
idol, shrine, dune, cafe, mecha, spirit, sunset,
captain, lookout, galley.

## on the bar

four blocks = Start · app icons = switch or minimise · CPU, RAM, battery · clock ·
half circle = change world · X twice = quit

The character stands on any desktop icon that is not covered by a window; with none in view it stays on the bar.
It reads icon positions from Explorer and never moves them.

## how the failsafe works

`--replace` first starts a second copy of the program (the *guard*), which only waits for the bar
to end. However the bar ends, including being killed, the guard puts the taskbar back.
The previous taskbar setting is written to a file first, so `--restore` works even after a reboot.

## what it cannot do (yet)

- **no tray icons, notifications, volume or Wi-Fi** — in `--replace` mode use Win+A and Win+N
- primary monitor only, bottom edge only
- does not follow a resolution or scaling change, or an Explorer restart: quit and start again
- apps are not grouped or pinned; if there are too many, the extra ones are left out
- not code-signed, does not start with Windows

It is a day-old hobby project. Keep `--restore` in mind.

## how it works (read in this order)

| file | read | question to answer |
|---|---|---|
| `src/canvas.rs` | pixels and blending | why store colour already multiplied by alpha? |
| `src/designs.rs` | the nineteen designs as data | why a table instead of nineteen functions? |
| `src/art.rs` | text pictures into pixels | why are the legs separate from the body? |
| `src/roam.rs` | running, leaping and fleeing | why pick the landing spot before jumping? |
| `src/layout.rs` | one list for drawing and clicking | what would go wrong with two lists? |
| `src/scene.rs` | wallpapers from sine waves | how do smooth hills turn blocky? |
| `src/win.rs` | the Windows half | why start the guard *before* hiding the taskbar? |

## add your own character

Copy an entry in `src/designs.rs` and edit its letter picture (12 wide, one letter = one pixel), then
`cargo run -- preview`. `cargo test` catches a row with the wrong width.

## license

MIT.
