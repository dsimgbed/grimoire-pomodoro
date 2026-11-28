# Pomodoro for Grimoire

A focus timer widget for [Grimoire](https://github.com/ganten1998/grimoire-scribe) 2.2.0 or
newer on the Kindle Scribe. It sits in a small window over your notebook.

## Install

In Grimoire: **Library > Settings > Packages > Widgets > Install from repository...**, then enter
`dsimgbed/grimoire-pomodoro`. Open a notebook and tap the **Widgets** button to show it.

After updating from inside Grimoire, close the widget and open it again: a window that was
already open keeps running the old version.

## Use

- **Start / Pause / Resume** runs the current phase.
- **Skip** goes to the next phase. A skipped focus session is not counted.
- **Reset** rewinds a started phase. On a phase not started it reads **Clear** and zeroes the counts.

A focus session is followed by a short break, and every fourth one by a long break. When a phase
runs out, its replacement's title shows on a shaded band until you tap the widget. A tap that
arrives after a phase ran out but before the screen showed it does nothing else, so you never press
a button you had not seen.

## Settings

On the package's detail page, **Settings...**:

| setting | choices | default |
|---|---|---|
| Focus minutes | 15, 20, 25, 30, 45, 50, 60, 90 | 25 |
| Short break minutes | 3, 5, 10, 15 | 5 |
| Long break minutes | 10, 15, 20, 30 | 15 |
| Sessions before a long break | 2, 3, 4, 5, 6 | 4 |
| Countdown shows | minutes, seconds | minutes |
| Start the next phase by itself | on, off | off |

Counting in minutes refreshes the screen once a minute. Seconds refreshes it every second.

## Limits

These come from what Grimoire lets a widget do.

- **No sound.** The end of a phase only changes what is on screen.
- **A minimized or closed widget cannot alert you.** The time is still kept: it is worked out from
  the clock when the widget is next drawn.
- **The pen delays updates.** Grimoire does not redraw a widget while the pen is writing or near
  the screen, so the alert appears once you lift it away.

On the Grimoire x Zotero build, a Zotero paper's top bar (**Cite**, **Sync**) lies over the
title bar of a widget in the top right corner and takes its taps. Drag the widget down by the
left end of its title bar.

## Build

Needs Rust with the `wasm32-unknown-unknown` target, and a Grimoire checkout beside this one
(or `GRIMOIRE=path`).

```sh
make test    # the timer's unit tests
make pack    # builds pomodoro.wasm and writes its size and SHA-256 into package.yaml
make check   # opens it in Grimoire's headless runner (run `make headless` in Grimoire first)
```

`pomodoro.wasm` is committed because Grimoire installs it straight from the repository. Bump
`version` in `package.yaml` with every change to it, or installed copies will not update.
