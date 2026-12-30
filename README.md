<p align="center">
  <img src="docs/art/pascalvice-hero.svg" alt="PascalVice — a violet graphics chip against a coastal sunset" width="1200">
</p>

# PascalVice

**Graphics compatibility research for NVIDIA Pascal and the GTX 10 series.** PascalVice is the standalone continuation of PascalVODKA. This repository is the new home for project notes, reproducible graphics tests, and public issue tracking.

[What we're testing](#what-were-testing) · [Report an issue](https://github.com/CheatoOfficial/PascalVice/issues) · [Cheato](https://chea.to/)

> **Project launch:** This repository contains documentation and original artwork. There is no PascalVice executable or installer here yet. PascalVODKA's version numbers describe the old project, not a PascalVice release.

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

- **GTX 1080 Ti:** the primary test card from the PascalVODKA work. Results from it are not a support claim for the entire GTX 10 series.
- **Stability:** PascalVODKA had intermittent D3D12 device hangs on GTX 10 hardware. Short clean runs do not prove a fix.
- **Other hardware:** not validated for PascalVice. No AMD, Intel, or broader legacy GPU support is claimed.

## Help with testing

For a useful report, give the GPU and VRAM, driver and Windows version, the public test workload, settings, and the time to the first fault. Include rendered and presented rates separately if both are available. Attach a cropped capture or a redacted log rather than a full dump.

Please use public test workloads or material you are authorized to use and share. Do not post game files, proprietary binaries or shaders, leaked builds, or download links to them. This is an independent project, not affiliated with Rockstar Games, Take-Two, Microsoft, or NVIDIA.

## Where this came from

PascalVice follows **PascalVODKA**. The earlier work drew on **LarpCity / larp**, **skuza's VODKA**, **cicicitroen's pascal-gtx10**, and contributions from the wider compatibility community. The project name and artwork here are original; neither the name change nor this repository republishes the old source tree or binaries.
