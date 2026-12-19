<h1 align="center">
  <img src="icon.png" width="72" alt=""><br>
  Key Counter
</h1>

<p align="center"><a href="README.md">简体中文</a> · <strong>English</strong></p>
<p align="center">See which keys and shortcuts you use most and when your keyboard is busiest.</p>
<p align="center">Windows 10 / 11 (x64) · Portable · Offline</p>

![Today's keyboard heatmap with warmer colors for frequently used keys](preview/heatmap.png)

<p align="center">
  <img src="preview/activity-native.png" width="65.5%" alt="Daily activity with the busiest 15 minutes highlighted in gold">
  <img src="preview/ranking.png" width="32%" alt="Example of today's key rankings"><br>
  <em>Heatmap, daily activity and rankings with sample data. The interface supports Simplified Chinese and English.</em>
</p>

## Quick start

Run `KeyCounter.exe` to open today's heatmap. Minimizing keeps the app on the taskbar. Click **×** to hide it in the system tray and keep counting.

- **Click the tray icon** to reopen the heatmap. Hover over a key to see its count, share and rank.
- **Right-click the tray icon** to see the daily or all-time rankings, explore activity by date, pause counting or quit.

Press `Ctrl+C` once and the heatmap counts one press each for `Ctrl` and `C`. The rankings count one use of `Ctrl+C`.

## Privacy

Key Counter stores only aggregate counts on your PC. It never saves typed text or the order of keystrokes. Keys pressed in password fields also count, so you can pause before entering sensitive information.

## Data storage

All data is stored under `%LOCALAPPDATA%\KeyCounter\` (usually `C:\Users\<your username>\AppData\Local\KeyCounter`):

| File | Contents |
|---|---|
| `statistics.json` | Aggregate key counts for today and all time |
| `activity\YYYY-MM.json` | Activity records by month, one file per month |
| `lang.txt` | Interface language preference |
| `instance.lock` | Single-instance lock, managed by the app |

Quit from the tray menu before backing up or restoring files. Monthly records can also be viewed read-only via **Open local monthly record** on the Activity page.

## Build from source

Requires Windows x64, Rust stable (MSVC toolchain), Visual Studio C++ build tools and the Windows SDK.

```powershell
cargo test --locked              # run tests
cargo build --release --locked   # build
```

The executable is produced at `target\release\KeyCounter.exe`. It is statically linked against the CRT, so no extra runtime is needed — just copy this single exe to any folder to run it. The app is portable and needs no installer; copying the exe is the whole packaging step.

[Usage and build guide (Chinese)](GUIDE.md) · [Tray menu screenshot](preview/menu.png)

---

Made by **Luxuff** with help from **OpenAI Codex** and **WorkBuddy** · [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0)
