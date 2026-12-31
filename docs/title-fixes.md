# Title fixes and the optional car-detail scale

These changes are for title version 1.0.2.1. Each hook checks its original
instructions before installing. An unknown title build is left untouched.

The three title-side fixes are off by default. Two of ten short test runs
with them on ended in the GTX 10 GPU hang (0x887A0006), too few to say
whether they have a part in it:

| Switch in PascalVice.ini (PascalVODKA.ini in 0.9.22) | What it turns on |
| --- | --- |
| `LARP_STEADY_AREAS = 1` | Streaming viewpoints a script names now and then stay named in between. |
| `LARP_SPARE_JOBS = 1` | Extra jobs are lent when the title's own job pool is empty. |
| `LARP_OBJECT_ROOM = 1` | More room in the nearby-object and named-object pools. |

## Optional: car detail

`LARP_CAR_DETAIL = 0.5` halves the game's own car-detail distance. Fine car
parts disappear nearer the camera, which can reduce draw calls. This is a
visible quality trade-off, **not** a free graphics improvement.

- Unset, `0`, `off`, or `1`: no car-detail hook is installed.
- Positive values are clamped to 0.1–1.5. Values above 1 retain detail farther away.
- NaN, infinity, negative values, and malformed text are rejected without patching this function.
- This option is read at launch; restart the game after changing it.

No performance gain from the optional scale has been measured here yet.
The runtime log reports which title fixes were installed or left out.
These changes are not a confirmed fix for the GTX 10-series GPU hang or
the indoor fog and white specks.

Sources: RUM 70978ad; the originating Tequila, Mandy, and Darner changes
are credited in the source files and `CREDITS.md`.
