# CPUs without AVX2

For Intel processors before Haswell, such as an i5-2500K, i7-3770 or Xeon E5-2690 v2.

The game was compiled for the console's processor, so its own code uses AVX2, FMA, BMI and F16C. An engine built for older
processors (`engine\vodka-v2.exe`, which the launcher picks by itself) is not enough: the game's files must be translated
too, once per game build.

<p align="center">
  <img src="art/cpu-fallback.svg" alt="CPU fallback matrix: AVX2 uses the main engine, AVX1 uses vodka-v2 with victory-ivb images, Core 2 Penryn SSE4.1 uses vodka-v1 with victory-core2 images in testing, and CPUs older than SSE4.1 are research only." width="1180">
</p>

## What to do

Nothing: press Play. `PascalVice.exe` (named `PascalVODKA.exe` in 0.9.22) sees the processor, starts `engine\vodka-v2.exe` instead of `engine\vodka.exe`, and
translates the game's files before the shaders are prepared. That took 14 seconds on a 16-core PC and takes longer on an
older one. It is done again only when the game's own files change. The translator runs in its own copy of Python
(`tools\ivb\python`), so nothing has to be installed. It writes `victory-ivb-*.dll` into `cache\images` and does not
change the game's files.

If it does not work, `logs\translate.log` says why. By hand, or for another PC: `tools\ivb\make-ivb-images.cmd
"C:\path\to\game" "C:\path\to\output"`, then copy the `victory-ivb-*.dll` files into `cache\images`.

Published releases support AVX1 (Sandy Bridge / Bulldozer) and newer. Core 2 Penryn (SSE4.1) support is in testing in draft PR #41; processors older than SSE4.1 are not supported yet.

## Older than Core 2 Penryn (pre-SSE4.1)

Draft PR #41 adds a baseline `x86-64` engine (`vodka-v1.exe`) and a `--target core2` translation to SSE4.1/SSSE3/SSE2 title images; instruction tests and a Bochs CPU-model smoke test pass, while the in-game run is pending. Processors older than Core 2 Penryn (Merom/Conroe/Kentsfield with SSSE3 but no SSE4.1, AMD K10 with SSE4a but no SSSE3, Athlon 64 with SSE2/SSE3) are research only. They would need a second lowering target that emits only SSE2/SSE3, plus a matching CPUID gate in the launcher and loader. The baseline v1 engine already exists, so the work is mostly in the translator and test matrix; these CPUs are far below the game's practical CPU needs, so expect very low frame rates.

## How it works

- `aot_patch_pe.py` finds every instruction such a processor lacks and `ivb_lower.py` replaces it with SSE4.2 and AVX
  code that gives the same result. Longer replacements go into a new `.ivb` section.
- The loader takes the translated files only on a processor that lacks the instructions. `LARP_IVB=1` takes them on any
  processor, to test them, `LARP_IVB=0` never does, and `LARP_IVB_DIR` names another folder for them.
- The translated code keeps scratch values in TLS slots 32 to 47, which the engine reserves when it starts.

## What was tested

With 0.9.20 the owner of an i7-3770 (Ivy Bridge) reported that the game starts and plays.

In PascalVODKA 0.9.9 the translated files reached the menu and the world on a Xeon E5-2690 v2 (Ivy Bridge). On Sandy
Bridge they have only been tested by comparing results on a newer processor.

## Credit

Based on the prototype `qwowoodkdjdjrrbfj` shared in
[skuza-oss/vodka#815](https://github.com/skuza-oss/vodka/issues/815) (GPL-3.0-or-later).
