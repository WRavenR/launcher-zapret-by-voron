# Third-Party Notices

LauncherZapretByVoron is a wrapper/GUI around the open-source **zapret** DPI-bypass
tooling. The following third-party components are bundled (as unmodified binaries
and/or scripts) or depended upon. They are **not** covered by the project's MIT
license and remain under their own terms, reproduced below.

LauncherZapretByVoron is an **independent** project. It is **not affiliated with,
endorsed by, or sponsored by** bol-van, Flowseal, basil00 (WinDivert), the Cygwin
project, or any of the upstream authors. Trademarks and names belong to their
respective owners and are used for attribution only.

---

## 1. zapret-discord-youtube (scripts, lua, lists) — MIT

Source: https://github.com/Flowseal/zapret-discord-youtube
Upstream engine: https://github.com/bol-van/zapret (MIT)

The `engine/` folder ships scripts and lua modules originating from this project.

```
MIT License

Copyright (c) 2016-2026 bol-van
Copyright (c) 2024-2026 Flowseal

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 2. WinDivert — LGPLv3 / GPLv2 (binary, unmodified)

Source: https://github.com/basil00/WinDivert

`engine/bin/WinDivert.dll` and `engine/bin/WinDivert64.sys` are included
**as-is, without modification**. WinDivert is licensed under your choice of:

1. GNU Lesser General Public License (LGPL) Version 3, or
2. GNU General Public License (GPL) Version 2.

The corresponding source code and license terms are available at
https://github.com/basil00/WinDivert . This project does not link against or
modify WinDivert; it only ships the unmodified binaries required to run the
zapret engine.

---

## 3. Cygwin runtime (cygwin1.dll) — GPL with runtime exception

`engine/bin/cygwin1.dll` is the Cygwin runtime (GPLv3 with the Cygwin runtime
exception). It is shipped unmodified as a runtime dependency of the upstream
engine binaries. Source: https://www.cygwin.com/

---

## 4. Rust crates (build-time)

The Tauri/Rust application depends on public crates from crates.io
(e.g. Tauri, serde, etc.). Each crate is distributed under its own license
(MIT and/or Apache-2.0). A vendored copy is **not** published; dependencies are
fetched from crates.io at build time.