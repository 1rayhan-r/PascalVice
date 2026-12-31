<p align="center">
  <img src="docs/art/pascalvice-hero.svg" alt="PascalVice — a violet graphics chip against a coastal sunset" width="1200">
</p>

# PascalVice

**PascalVice is the official continuation of PascalVODKA**, maintained by Cheato and contributors. It is an unofficial Windows compatibility layer for running your own copy of the supported Xbox Series title on NVIDIA GTX 10-series (Pascal) GPUs. The GTX 1080 Ti is the primary test card, not a guarantee of compatibility across the series.

**[Download](https://github.com/CheatoOfficial/PascalVice/releases/latest)** · **[Report an issue](https://github.com/CheatoOfficial/PascalVice/issues/new/choose)** · **[Contribute](https://github.com/CheatoOfficial/PascalVice/blob/main/CONTRIBUTING.md)** · **[Pull requests](https://github.com/CheatoOfficial/PascalVice/pulls)**

## Download and play

1. Download [the v0.9.22 release](https://github.com/CheatoOfficial/PascalVice/releases/tag/v0.9.22) and its companion checksum. The archive is named `PascalVODKA-0.9.22.7z` because this release kept the legacy name. Verify the download as described in the [player and troubleshooting guide](docs/support.md).
2. Extract the whole archive to a writable folder. Run **`PascalVODKA.exe`**. If automatic discovery fails, use **Browse** to select your own local installation (the folder containing `game_scarlett_master.exe`).
3. Press **Play**. The first run prepares shaders; allow roughly 15–25 minutes, depending on the system. In-game, **F9** opens the performance display and **F10** opens settings.

**Development builds:** the renamed `PascalVice.exe` launcher includes automatic update checks and a **Check for updates** button. The published v0.9.22 launcher does not have this yet; upgrade it manually when a new version is published. See [how updates work](docs/support.md#updating-pascalvice).

Start with Windows 10 or 11, a GTX 10-series GPU with at least 4 GB of VRAM and a current driver, 16 GB of RAM, and 20 GB of free space. These are starting guidelines, not a support guarantee. On compatible CPUs without AVX2, the launcher selects the second engine and prepares translated images automatically; a CPU without AVX is not supported. See the [legacy CPU guide](docs/legacy-avx1-cpu.md) for what has actually been tested.

**Known limits:** GTX 10-series cards can still hit the D3D12 device hang (`0x887A0006`); the optional **Hang workaround** costs performance and is not a proven fix. Indoor haze and bright particles remain open issues. The RX 580 and other GPUs without enhanced barriers are not supported by this release. See the [support guide](docs/support.md) and [changelog](CHANGELOG.md) before changing settings or reporting a regression.

## What we work on

<p align="center">
  <img src="docs/art/compatibility-map.svg" alt="Three research tracks: mesh fallbacks, lighting fallbacks, and frame pacing" width="1200">
</p>

| Track | What we're testing |
| --- | --- |
| Geometry | Mesh-shader emulation on Pascal: correct geometry first, then draw counts and GPU frame time. |
| Lighting | Fallback paths for hardware without usable ray tracing, checked indoors and outdoors in matched conditions. |
| Rendering and pacing | Native-resolution and ultrawide rendering, FSR and XeSS upscaling, and frame generation including MVFG. Report rendered and displayed rates separately. |
| Older systems | Legacy AVX CPU paths, shader preparation, stability diagnostics, and the Windows launcher. |

## Build and contribute

**Testers, documentation contributors, developers and people working with coding agents are welcome.** A reproducible report on older hardware is as useful as a patch.

- **Test or report:** search [existing issues](https://github.com/CheatoOfficial/PascalVice/issues?q=is%3Aissue), then submit a [bug report, benchmark, or feature request](https://github.com/CheatoOfficial/PascalVice/issues/new/choose). Follow the [benchmark protocol](docs/benchmarking.md) for comparisons.
- **Send a patch:** read the [contributor guide](https://github.com/CheatoOfficial/PascalVice/blob/main/CONTRIBUTING.md), fork the repo, and open a [pull request](https://github.com/CheatoOfficial/PascalVice/pulls) against `main`. Use a draft for work that isn't ready for review.
- **Work with an agent:** use the checked-in [AGENTS.md](https://github.com/CheatoOfficial/PascalVice/blob/main/AGENTS.md) for repository conventions, safe test boundaries, and evidence requirements. A human contributor owns the result.
- **Build:** use the pinned Rust toolchain, MSVC C++ Build Tools and a Windows SDK with DXC. From the repository root, run `Build.cmd`; the local package is written to `dist\PascalVice`. The script's output is not the published v0.9.22 archive. See the [build and source map](docs/development.md) for commands, outputs and caveats.
- **Report a security issue:** use [private vulnerability reporting](https://github.com/CheatoOfficial/PascalVice/security/advisories/new); see the [security policy](https://github.com/CheatoOfficial/PascalVice/blob/main/SECURITY.md).

## Project history and attribution

1. The original PascalVODKA integrated [pascal-gtx10](https://github.com/cicicitroen/pascal-gtx10) into VODKA, which came from the larp and VIctory compatibility-layer lineage. The original line is preserved through [v0.9.17](https://git.chea.to/cheato/PascalVODKA/src/tag/v0.9.17).
2. Fahad0141's [BudgetVice](https://github.com/Fahad0141/budgetvice) forked PascalVODKA, moved to a newer VODKA base, and added its own performance and compatibility work. PascalVODKA reintegrated that work in its `-pv` releases. When PascalVODKA restored its own version numbering, [1.0.0-pv20](https://git.chea.to/cheato/PascalVODKA/releases/tag/v1.0.0-pv20) became v0.9.18.
3. Development now continues as **PascalVice**. See [CREDITS.md](CREDITS.md) for attribution, including [deVIant-2](https://github.com/DanShag/deVIant-2), [Tequila](https://github.com/recompdev/tequila), RUM and other upstream contributors. [Historical engineering notes](docs/history.md) distinguish inherited results from current testing.

- **Canonical repository:** [GitHub](https://github.com/CheatoOfficial/PascalVice) for development, releases, issues and PRs.
- **Source mirrors:** [Cheato Git](https://git.chea.to/cheato/PascalVice) · [GTA Hub](https://git.gtahub.st/CheatoOfficial/PascalVice). Mirrors may lag; file new reports on GitHub.
- **Legacy archives:** [Cheato Git PascalVODKA](https://git.chea.to/cheato/PascalVODKA) · [GTA Hub PascalVODKA](https://git.gtahub.st/CheatoOfficial/PascalVODKA).
- **Website:** [chea.to](https://chea.to/).

The workspace is **GPL-3.0-or-later**; see [LICENSE](LICENSE) [NOTICE.md](NOTICE.md) and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). Supply your own authorized game files. Do not share game files, saves, proprietary assets, or links to leaked material. PascalVice is an independent project, not affiliated with the game's developers or publisher.
