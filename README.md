<p align="center">
  <img src="docs/art/pascalvice-hero.svg" alt="PascalVice - a violet graphics chip against a coastal sunset" width="1200">
</p>

# PascalVice

**Graphics compatibility research and a working compatibility layer for NVIDIA Pascal and the GTX 10 series.** PascalVice is the standalone continuation of PascalVODKA. This repository holds the source code, project notes, reproducible graphics tests, and public issue tracking.

[Download the build](https://github.com/CheatoOfficial/PascalVice/releases/latest) · [Report an issue](https://github.com/CheatoOfficial/PascalVice/issues) · [Cheato Git mirror](https://git.chea.to/cheato/PascalVice) · [GTA Hub mirror](https://git.gtahub.st/CheatoOfficial/PascalVice) · [Cheato](https://chea.to/)

> **Latest release:** [PascalVice 0.9.22](https://github.com/CheatoOfficial/PascalVice/releases/tag/v0.9.22) — the current tested build, carried over from PascalVODKA 0.9.22. The package keeps the `PascalVODKA.exe` launcher name for this release. Source for this release is in this repository at the `v0.9.22` tag.

## Download and play

1. Download `PascalVODKA-0.9.22.7z` from [Releases](https://github.com/CheatoOfficial/PascalVice/releases/latest) and unpack it.
2. Start **`PascalVODKA.exe`**. It looks for your copy of the game on your drives; **Browse** picks the folder by hand (the one with `game_scarlett_master.exe` in it).
3. Press **Play**. The first time, it prepares the game's shaders, which takes about 15 to 25 minutes.

You need Windows 10 or 11, a GTX 10 card with 4 GB or more and a current driver, 16 GB of RAM and 20 GB of free disk space. On a CPU without AVX2 the launcher selects a second engine and translates the game's files itself; a CPU without AVX at all cannot run the game. See [docs/pascalvodka-0.9.22-README.md](docs/pascalvodka-0.9.22-README.md) for the full usage notes and [CHANGELOG.md](CHANGELOG.md) for what changed in each release.

## What we're testing

<p align="center">
  <img src="docs/art/compatibility-map.svg" alt="Three research tracks: remap mesh work, test lighting fallbacks, and measure frame pacing" width="1200">
</p>

| Track | Question | How to judge it |
| --- | --- | --- |
| Geometry | Can a fallback keep meshes correct on cards without hardware mesh shaders? | Missing geometry, draw counts, and GPU frame time in the same view. |
| Lighting | What does a non-ray-traced fallback keep, and what does it sacrifice? | Matched indoor and outdoor captures with exposure and time of day held constant. |
| Frame pacing | Does output look smoother without hiding slow rendered frames? | Rendered FPS, presented FPS, frame-time percentiles, and long gaps reported separately. |

## Hardware and stability

- **GTX 1080 Ti:** the primary test card. Results from it are not a support claim for the entire GTX 10 series.
- **Stability:** GTX 10 cards can still hit the known D3D12 device hang (`0x887A0006`). The launcher has an optional **Hang workaround** row (off by default, about 16% fps cost) that one GTX 1080 Ti owner reported helped for about two hours; it is not a proven fix. Short clean runs do not prove a fix.
- **Other hardware:** the RX 580 and other cards without enhanced barriers are not supported yet. No broader AMD, Intel, or legacy GPU support is claimed.

## Build from source

The source is in this repository (Rust workspace, `Build.cmd`). Install [Rust](https://rustup.rs) and Visual Studio's C++ build tools with the Windows SDK, then run `Build.cmd`. The result is `dist\BudgetVice`; move it out of the source folder before you play. More build and usage notes are in [docs/pascalvodka-0.9.22-README.md](docs/pascalvodka-0.9.22-README.md).

Key files:
- [apps/](apps/) — launcher (`vice`) and engine (`larp`)
- [crates/](crates/) — shader translator, GPU layer, audio, ultrawide and other crates
- [shaders/replace/](shaders/replace/) — replacement shaders and credits
- [docs/](docs/) — history, legacy CPU guide, frame-heap-race note, title fixes
- [CREDITS.md](CREDITS.md) and [LICENSE](LICENSE) (GPL-3.0)

## Help with testing

For a useful report, give the GPU and VRAM, driver and Windows version, the public test workload, settings, and the time to the first fault. Include rendered and presented rates separately if both are available. Attach a cropped capture or a redacted log rather than a full dump.

Please use public test workloads or material you are authorized to use and share. Do not post game files, proprietary binaries or shaders, leaked builds, or download links to them. This is an independent project, not affiliated with Rockstar Games, Take-Two, Microsoft, or NVIDIA.

## Where this came from

PascalVice follows **PascalVODKA**, which was built on **[BudgetVice](https://github.com/Fahad0141/budgetvice)** by Fahad0141 (the base engine) with ports from **[deVIant-2](https://github.com/DanShag/deVIant-2)** by DanShag and **[Tequila](https://github.com/recompdev/tequila)** by recompdev, on top of **[VODKA](https://github.com/skuza-oss/vodka)** by skuza and **[larp](https://github.com/larpcity/larp)**. Earlier work also drew on **cicicitroen's pascal-gtx10**, **LarpCity/larp**, and contributions from the wider compatibility community; full credits are in [CREDITS.md](CREDITS.md). The PascalVice name and artwork are original. GPL-3.0.
