# PascalVODKA

> Archived 0.9.22-era instructions. Use the [current PascalVice support guide](support.md) for downloads, checksum verification, and issue reporting.

[Releases](https://git.chea.to/cheato/pascalvodka/releases) · [Report an issue](https://git.chea.to/cheato/pascalvodka/issues) · [chea.to](https://chea.to)

Plays your own copy of the game on **NVIDIA GTX 10 (Pascal) graphics cards**, which have no mesh shaders and no usable ray tracing. Tested on a GTX 1080 Ti.

**Built on [BudgetVice](https://github.com/Fahad0141/budgetvice) by Fahad0141**, with ports from [deVIant-2](https://github.com/DanShag/deVIant-2) by DanShag and [Tequila](https://github.com/recompdev/tequila) by recompdev, on top of VODKA by skuza and larp. Everyone else is named in [CREDITS.md](../CREDITS.md).

## Play

1. Download `PascalVODKA-0.9.22.7z` from the [PascalVice release](https://github.com/CheatoOfficial/PascalVice/releases/tag/v0.9.22), verify the checksum, and unpack it, for example into `C:\Games`.
2. Start **`PascalVODKA.exe`**. It looks for your copy of the game on your drives; **Browse** picks the folder by hand (the one with `game_scarlett_master.exe` in it).
3. Press **Play**. The first time, it prepares the game's shaders, which takes about 15 to 25 minutes. It may ask once for administrator rights, to raise a limit of the NVIDIA driver.

You need Windows 10 or 11, a GTX 10 card with 4 GB or more and a current driver, 16 GB of RAM (leave Windows' page file on automatic) and 20 GB of free disk space. On a CPU without AVX2 (Intel before Haswell, such as an i7-3770) the launcher starts a second engine and translates the game's own files once, by itself ([legacy CPU guide](legacy-avx1-cpu.md)). A CPU without AVX at all cannot run the game. The launcher is unsigned; verify the source and checksum before running it.

In the game: **F10** settings, **F9** frame rate, **Alt+Enter** full screen. Your saves are in the `data` folder.

## In the launcher

- **Frame-rate target:** counts the frames you see, and lowers render scale, then detail, step by step to get there.
- **Frame generator:** Auto (MVFG, built in), XeSS (Intel) or FSR (AMD). On GTX 10 cards they show at most 2x.
- **Upscaler:** Auto, FSR or XeSS.
- **Hang workaround:** off unless you turn it on. For GTX 10 cards that crash with 0x887A0006. It lowers the frame rate and is not a proven fix.
- **Share stats:** off unless you turn it on. The launcher can send hardware, settings and frame times after a game, with a random install ID.

## Known problems

- **The card can hang** (`0x887A0006`, the picture freezes and the game closes). It has been seen on a GTX 1080 and a GTX 1080 Ti, and in other GTX 10 forks. The cause is not known yet. If it happens to you, add `LARP_D3D12_DRED = 1` at the bottom of `PascalVODKA.ini`, play until it happens again, and attach `logs\last.log` to an issue.
- **AMD cards without enhanced barriers, such as the RX 580, are not supported yet.**

## Build it yourself

Install [Rust](https://rustup.rs) and Visual Studio's C++ build tools with the Windows SDK, then run `Build.cmd`. The result is `dist\BudgetVice`; move it out of the source folder before you play. The release zips also carry deVIant-2's `shader-replace` folder in place of the one built here.

## History

Up to 0.9.17, PascalVODKA was its own port of the GTX 10 pack onto VODKA 0.7.5. That source is at the tag [v0.9.17](https://git.chea.to/cheato/pascalvodka/src/tag/v0.9.17). BudgetVice started from it, moved it to VODKA 0.9.1 and added performance work; PascalVODKA then reintegrated BudgetVice. Those releases were numbered 1.0.0-pv1 to pv21 for a while; pv20 is 0.9.18 and pv21 is 0.9.19. BudgetVice's own measurements are in the [historical engineering notes](history.md).

Licence: [GPL-3.0-or-later](../LICENSE), with separate third-party notices. Made with AI assistance (Claude Code). Use your own authorized game files. This project is not affiliated with the game's makers.
