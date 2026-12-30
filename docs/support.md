# Player and troubleshooting guide

GitHub is the current home for [downloads](https://github.com/CheatoOfficial/PascalVice/releases/latest) and [support issues](https://github.com/CheatoOfficial/PascalVice/issues/new/choose). The v0.9.22 archive and executable still use the PascalVODKA name. See [release notes](../CHANGELOG.md) and the [archived 0.9.22 instructions](pascalvodka-0.9.22-README.md) for version-specific context.

## Verify and install 0.9.22

Download both assets from the [official v0.9.22 release](https://github.com/CheatoOfficial/PascalVice/releases/tag/v0.9.22). In PowerShell, from the download folder:

```powershell
$archive = 'PascalVODKA-0.9.22.7z'
$expected = ((Get-Content -LiteralPath "$archive.sha256" -Raw).Trim() -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Checksum mismatch; do not extract or run this download.' }
```

Extract the full archive to a writable folder. Start `PascalVODKA.exe`, select your authorized local game installation if necessary, and press **Play**. Let first-run shader preparation finish. Allow about 15–25 minutes on a typical first run; the time varies. If updating, back up `data` and your launcher settings first. Test a fresh extraction separately before mixing files between versions.

## Updating PascalVice

The published **0.9.22** build must be updated manually. In builds with the new launcher, **PascalVice.exe** checks GitHub for a newer stable release at startup. Use **Check for updates** to check again. Nothing downloads or installs without your confirmation. To turn off the startup check, create an empty `PascalVice.update-off` file next to the launcher; the button still works.

After approval, the launcher downloads the official versioned ZIP and verifies its size and SHA-256 against GitHub's release metadata. It installs in a new sibling folder, copies the launcher configuration and default `data` folder, and opens the new launcher. Keep using that new copy; old shortcuts still open the old launcher. The old folder remains available as a rollback. Default saves in the two folders are independent after the update, and prepared shaders are copied if the drive keeps at least 10 GB free. The new version checks them and prepares only what changed; otherwise it prepares all of them again. Absolute custom save/cache paths stay as configured; relative custom paths or linked default saves require a manual move. The old folder still holds several GB of shaders. You can delete it once the new version starts and shows your saves, unless a custom save or cache path in `PascalVice.ini` points into it.

For a manual upgrade from PascalVODKA, download and extract the new release into a new folder, copy your backed-up `data` and `PascalVODKA.ini` beside `PascalVice.exe`, then launch it. It reads `PascalVODKA.ini` (or the older `vice.ini`) when `PascalVice.ini` is absent. Check custom paths before playing if you used them.

## Common problems

| Symptom | What to check or report |
| --- | --- |
| Does not launch or stays on shader preparation | Report whether it is a fresh or warmed cache, how long it ran, the last progress message, and relevant lines from `logs\last.log`. If using a CPU without AVX2, see the [legacy CPU guide](legacy-avx1-cpu.md) and check `logs\translate.log`. |
| Freeze or exit with `0x887A0006` | Record exact time in the world, scene, driver, and whether **Hang workaround** was on. It is off by default, can cost about 16% FPS in the recorded 1080 Ti test, and is not a fix. If you can safely retry, add `LARP_D3D12_DRED = 1` to `PascalVice.ini` (`PascalVODKA.ini` in 0.9.22) and keep a redacted excerpt around the error. |
| White specks or blue haze indoors | Report location, time of day, lighting preset, and matched captures if possible. No verified fix is available in 0.9.22. |
| Lower FPS or changed image quality | Include output and render resolution, upscaler and mode, frame generation, and target FPS. Disable the frame-rate target for a fixed-settings comparison. Read the [benchmark protocol](benchmarking.md). |
| Unsupported GPU | A GTX 1080 Ti result does not generalise to every GPU. The RX 580 and other GPUs without enhanced barriers are not supported by 0.9.22. |

Opt-in **Share stats** is off by default and is not needed to submit a useful issue. Record the exact release or commit, GPU/VRAM, CPU, driver, Windows build, steps, expected/actual result, and whether the result repeats. Before posting, remove private paths, usernames, tokens, install IDs, and unrelated content. Don't attach game files, saves, proprietary shaders, binaries or full memory dumps. Use the [private reporting channel](https://github.com/CheatoOfficial/PascalVice/security/advisories/new) for software vulnerabilities.
