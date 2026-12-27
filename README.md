# CritterBar — a tiny pixel taskbar with someone living on it

Rust + raw Win32, for Windows 11. Written by **Claude** (Anthropic's AI) for Chirag to study;
the comments are a learning journal.

A character walks along the top of your taskbar, goes over to whichever window you switch to,
jumps when you click them and dozes off when you step away. Two worlds, one click apart.

**Blockland**, with Moss the lantern carrier:

![Blockland bar](docs/bar-blockland.png)
![Blockland wallpaper](docs/wallpaper-blockland.png)

**Sakura Night**, with Yuzu the fox-eared courier:

![Sakura bar](docs/bar-sakura.png)
![Sakura wallpaper](docs/wallpaper-sakura.png)

Both characters and every pixel are original and drawn by code. No game or anime assets.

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
| `wallpaper [blockland\|sakura]` | paint a wallpaper at your screen size into `%APPDATA%\CritterBar` |
| `wallpaper blockland --set` | paint it and use it |
| `wallpaper --undo` | go back to the wallpaper you had before |
| `preview` | regenerate the pictures above into `docs/` |

## on the bar

four blocks = Start · app icons = switch or minimise · CPU, RAM, battery · clock ·
half circle = change world · X = quit · click the character = jump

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
| `src/art.rs` | characters typed as text | why are the legs separate from the body? |
| `src/pet.rs` | the walking state machine | what makes it fall asleep? |
| `src/layout.rs` | one list for drawing and clicking | what would go wrong with two lists? |
| `src/scene.rs` | wallpapers from sine waves | how do smooth hills turn blocky? |
| `src/win.rs` | the Windows half | why start the guard *before* hiding the taskbar? |

## add your own character

Edit the letter pictures in `src/art.rs` (12 wide, one letter = one pixel), then
`cargo run -- preview`. `cargo test` catches a row with the wrong width.

## license

MIT.
