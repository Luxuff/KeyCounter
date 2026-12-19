<h1 align="center">
  <img src="icon.png" width="72" alt=""><br>
  Key Counter
</h1>

<p align="center"><strong>简体中文</strong> · <a href="README_EN.md">English</a></p>
<p align="center">看看你最常用哪些按键和快捷键，以及一天中哪段时间敲键盘最多。</p>
<p align="center">Windows 10 / 11（x64） · 免安装 · 离线运行</p>

![今日键盘热力图，颜色越暖表示使用越频繁](preview/heatmap.png)

<p align="center">
  <img src="preview/activity-native.png" width="65.5%" alt="全天按键次数，金色柱标出最繁忙的 15 分钟">
  <img src="preview/ranking.png" width="32%" alt="今日按键排行榜示例"><br>
  <em>键盘热力图、活跃时段与排行榜（示例数据）</em>
</p>

## 快速上手

双击 `KeyCounter.exe`，今日热力图会自动打开。最小化时任务栏图标仍在。点击 **×** 后，程序收回托盘并继续统计。

- **单击托盘图标**可重新打开热力图。悬停在键帽上，查看次数、占比和排名。
- **右键点击托盘图标**可查看今日榜、累计榜或某一天的活跃时段，也可以暂停统计或退出。

按一次 `Ctrl+C`，热力图中 `Ctrl` 和 `C` 各加一次，排行榜中 `Ctrl+C` 加一次。

## 隐私

程序只在本机保存汇总次数，不保存输入内容或按键顺序。密码框内的按键也会计数，输入敏感信息前可暂停统计。

## 数据存储位置

全部数据保存在 `%LOCALAPPDATA%\KeyCounter\`（通常是 `C:\Users\<用户名>\AppData\Local\KeyCounter`）：

| 文件 | 内容 |
|---|---|
| `statistics.json` | 今日与累计的按键次数汇总 |
| `activity\YYYY-MM.json` | 按月的活跃时段记录，每月一个文件 |
| `lang.txt` | 界面语言偏好 |
| `instance.lock` | 单实例运行锁，由程序自动管理 |

备份或恢复前请先从托盘菜单退出程序。月度记录也可以在「活跃时段」页面点「打开本地月度记录」只读查看。

## 从源码构建

需要 Windows x64、Rust stable（MSVC 工具链）、Visual Studio C++ 构建工具和 Windows SDK。

```powershell
cargo test --locked              # 测试
cargo build --release --locked   # 构建
```

生成的可执行文件在 `target\release\KeyCounter.exe`。程序静态链接 CRT，不需要额外运行库；把这个 exe 单独复制到任意目录即可运行。项目为免安装单文件，没有安装程序，复制 exe 就是全部打包步骤。

[使用与构建指南](GUIDE.md) · [托盘菜单截图](preview/menu.png)

---

**Luxuff** 开发，**OpenAI Codex**、**WorkBuddy** 辅助 · [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0)
