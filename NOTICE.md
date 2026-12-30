# Notice

PascalVice is free software under the **GNU General Public License, version 3 or later** (GPL-3.0-or-later). The text of version 3 is in [LICENSE](LICENSE). There is no warranty.

PascalVice is an unofficial compatibility layer. It is not made or endorsed by the title's makers or by Microsoft, NVIDIA, AMD or Intel; their names belong to them. No game files are included, and none may be added.

## Where the code comes from

Newest first. Each step builds on the one below it.

1. **PascalVice**, by Cheato and contributors: the current name and home. Its first source import is the PascalVODKA 0.9.22 tree.
2. **PascalVODKA 0.9.18 to 0.9.22** (at first numbered 1.0.0-pv): rebuilt on BudgetVice's engine. Some work from 0.9.17 did not come along; see [PARITY.md](PARITY.md).
3. **[BudgetVice](https://github.com/Fahad0141/budgetvice) 1.0.0**, by Fahad Hussain (GPL-3.0). It continues gtx10-vodka-0.8, a fork of PascalVODKA 0.9 on a newer VODKA.
4. **PascalVODKA up to 0.9.17**, by CheatoOfficial and contributors: [pascal-gtx10](https://github.com/cicicitroen/pascal-gtx10), by cicicitroen and contributors (GPL-3.0), ported onto VODKA.
5. **[VODKA](https://github.com/skuza-oss/vodka)**, by skuza and contributors (GPL-3.0-or-later).
6. **larp** (GPL-3.0-or-later), the compatibility layer under all of these, and **[VIctory](https://github.com/Marvisak/VIctory)**, by Marvisak and contributors, where that layer began.

Some of these repositories are no longer online. Their links identify the source; they are not downloads.

Fixes also come from other forks, among them deVIant-2, Tequila, RUM and Darner. [CREDITS.md](CREDITS.md) names them with what each one gave, and [docs/history.md](docs/history.md) and the code name individual changes.

## Under other licences

[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) lists the libraries, fonts and runtimes that keep their own licences, and where each text is.

`third-party/meshemu` is GPL-3.0 with an added permission to combine it with Microsoft's DirectX Shader Compiler; the wording is in its [notices](third-party/meshemu/THIRD_PARTY_NOTICES.md).

## When you port a change

Name the project, author and commit or pull request in the code or commit, add the project to [CREDITS.md](CREDITS.md), and keep its licence text. If the change brings files under another licence, add them to THIRD-PARTY-NOTICES.txt and to the licence list in `scripts/build.ps1`.
