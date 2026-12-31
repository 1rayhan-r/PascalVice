# Map of the repository

What is where. Search this page for a topic word, then open the path; the file itself is the source of truth. To build or test, start with the [development guide](docs/development.md).

A change that adds, moves or removes a crate, app, tool, third-party folder, top-level document or `docs/` page updates this map too. `crates/larp-core/tests/repo_map.rs` checks it (`cargo test --locked -p larp-core --test repo_map`).

## Rules and status

- `README.md`: overview, download, known limits, project history.
- `AGENTS.md`: rules for AI agents. Topics: scope, evidence, what needs approval.
- `CONTRIBUTING.md`: how to contribute. Topics: reports, patches, porting from other forks.
- `CODE_OF_CONDUCT.md`: how we treat each other.
- `SECURITY.md`: private vulnerability reports.
- `CHANGELOG.md`: what changed in each release, for players.
- `PARITY.md`: what PascalVODKA 0.9.17 had and where it is now. Topics: lost features, launcher rows, F10.
- `CARRY.md`: changes from earlier versions and other forks still to bring over, and those turned down.
- `NOTICE.md`: licence of this project and where its code comes from.
- `CREDITS.md`: people and projects, each with what they contributed.
- `THIRD-PARTY-NOTICES.txt`: other people's code and files under their own licences, with where each licence text is.
- `LICENSE`: GPL version 3.
- `.github/`: issue forms and the pull request template.

## Programs

- `apps/vice/`: the launcher, Cargo package `vice`. Topics: rows (`choices.rs`), switches passed to the engine (`engine.rs`), shader preparation, survey, window and art.
- `apps/larp/`: the engine, Cargo package `larp`, shipped as `vodka.exe`. Topics: commands, run, shader preparation, native mods, Agility SDK choice (`agility.rs`), fixes to the title's code (`title_fixes`), compiling the replacement shaders (`build.rs`), the indirect-light tuning file (`ambient-live.txt`).

## Libraries

- `crates/larp-core/`: paths, logging, and the guard that keeps game data out of the source tree.
- `crates/larp-deflate/`: zlib decompression with libdeflate.
- `crates/larp-formats/`: texture layouts, BCPack textures, XMA sound.
- `crates/larp-game/`: what is specific to the title. Topics: containers, build identities, hooks, button prompts, early pipelines.
- `crates/larp-gpu/`: Direct3D 12. Topics: command lists, memory, descriptors, pipelines, mesh emulation (`meshemu.rs`, `meshdrain.rs`), indirect-light stand-in (`ambient.rs`), ray tracing (`rt.rs`), upscalers, frame generation (`dlssfg.rs`, `mvfg.rs`), presenting and VSync (`host.rs`), crash reports.
- `crates/larp-hle/`: the console system calls the title makes. Topics: files, saves, audio, input, storage, memory, settings and the F10 rows (`settings.rs`).
- `crates/larp-loader/`: runs the title's own x86-64 code. Topics: loading, patching, thread storage, crash handling, images for CPUs without AVX2.
- `crates/larp-opus/`: Opus sound with libopus.
- `crates/larp-overlay/`: how the F9 panel, F10 menu and notices look. Topics: theme, fonts, drawing.
- `crates/larp-pe/`: reads Windows executables.
- `crates/larp-pipeline/`: converts the player's files into the cache.
- `crates/larp-shader/`: translates the title's shaders. Topics: DXBC, DXIL, GFX10, lowering for Pascal, barycentrics, wave size.
- `crates/larp-tracy/`: optional Tracy profiler hooks.
- `crates/larp-ultrawide/`: VI-Ultrawide, built in.

## Shaders, tools and third-party code

- `shaders/replace/`: replacement shaders by program hash. Its `README.md` has the rules and where they come from.
- `scripts/build.ps1`: builds and packs a release; downloads the pinned runtimes and checks their SHA-256. `Build.cmd` runs it.
- `tools/ivb/`: translates the title's code for CPUs without AVX2.
- `third-party/agility/`: Microsoft's Direct3D 12 runtime.
- `third-party/libdeflate-1.27/`: libdeflate source.
- `third-party/meshemu/`: the mesh-shader emulation: `d3d12.dll` proxy, shader converter, skip lists.
- `third-party/opus-1.5.2/`: libopus source.
- `third-party/notices.txt`: licence texts of code that has no licence file of its own here.

## Documents

- `docs/support.md`: player guide. Topics: verify the download, common problems, what to report.
- `docs/development.md`: build environment, local package, which checks to run.
- `docs/benchmarking.md`: how to compare performance fairly.
- `docs/history.md`: every engine change in detail, with its author and switch. Large: search it.
- `docs/title-fixes.md`: the optional fixes to the title's own code.
- `docs/legacy-avx1-cpu.md`: CPUs without AVX2.
- `docs/startup-frame-heap-race.md`: the crash about five seconds after the start, and its fix.
- `docs/pascalvodka-0.9.22-README.md`: the README of the 0.9.22 package, kept as it was.
