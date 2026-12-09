# MochiTodo (团子待办便签)

[English](#english) | [中文说明](#中文说明)

---

<a id="english"></a>
## English

![MochiTodo Preview (English)](docs/preview-en.svg)

**MochiTodo** is a lightweight, cute, always-on-top Windows desktop sticky note built with **Tauri v2** (Rust + WebView2). It helps you capture selected text or screenshot images into actionable todos with one hotkey — plus optional AI summarization.

### Features

- **Cute Mochi Monster 3-State Mascot**:
  - **Expanded**: Shows your todo list with the Mochi Monster perched on top and an unfinished counter badge.
  - **Completed**: Celebrates when all todos are checked off, then auto-collapses into a mint-green `✓` ball after 5 seconds.
  - **Sleeping**: Curled up into a cozy `Zzz` ball when empty; click or press your hotkey to wake it up.
- **3-in-1 Custom Global Hotkey** (default `Alt+Shift+T`, customizable in `⚙`):
  1. **Selected Text**: Highlight text in any app and press the hotkey to capture it into the confirm box.
  2. **Offline Image OCR**: Take a screenshot (`Win+Shift+S`, WeChat, etc.) or copy any image, then press the hotkey (or click `📷`) to extract text offline via **Windows WinRT OCR** (`zh-Hans-CN` / `en-US`).
  3. **Quick Add**: With nothing selected, pressing the hotkey wakes and focuses the sticky note.
- **OpenAI-Compatible LLM Summarization (`✨`)**:
  - Configure any OpenAI-compatible endpoint (DeepSeek, Qwen, Kimi, OpenAI, local Ollama) in `⚙`.
  - Turns long chat messages or requirement docs into concise, actionable todos while keeping the original text (and links) expandable on click.
- **One-Click AI Work Summary Export (`↓`)**:
  - Export raw todos grouped by date (`## YYYY-MM-DD`), **OR** turn casual daily notes into an executive-ready Markdown work report (Key Accomplishments / In Progress / Next Steps) without fabricating facts.

![AI Work Summary Showcase (English)](docs/demo-summary-en.svg)

- **Jumping-Jack Mochi Reminders (`⏰`)**:
  - Set custom reminders per todo (`+1m`, `+15m`, `Tomorrow 12:00`, or any date/time). When time is up, the todo shakes & glows and Mochi hops onto it doing jumping jacks!

<p align="center"><img src="docs/demo-reminder.png" width="280" alt="Jumping-Jack Mochi Reminder" /></p>
- **Resizable & Convenient**:
  - Clean 3-button toolbar (`📷`, `⋯`, `—`), hover-to-reveal item actions, inline edit (double-click or `✎`), completed-todo date & fuzzy search, built-in **Chinese / English** toggle, and Quick Guide.

### Development & Build

**Prerequisites**: Node.js 18+, Rust toolchain, Windows 10/11 (with WebView2 and Windows OCR language pack).

```bash
npm install
npm run tauri dev      # Run in development mode
npm run tauri build    # Build standalone Windows installer (~5-10 MB)
```

---

<a id="中文说明"></a>
## 中文说明

![团子待办便签预览（中文）](docs/preview.svg)

**团子待办便签 (MochiTodo)** 是一款基于 **Tauri v2**（Rust + WebView2）开发的轻量级可爱风 Windows 置顶待办便签。支持一键抓取划选文字、离线识别截图文字，并可接入大模型把长段消息自动总结成简短待办。

### 核心功能

- **团子小怪兽三态切换**：
  - **展开态（有未完成）**：完整奶黄虚线便签卡片，小怪兽趴在顶部，右上角显示未完成数量。
  - **完成态（全勾完）**：全部勾完后提示庆祝，5 秒后自动收起为薄荷绿 `✓` 小球。
  - **睡眠态（空待办）**：缩成冒 `Zzz` 的睡眠小球，点击或按热键即刻唤醒。
- **单热键三合一智能触发**（默认 `Alt+Shift+T`，可在 `⚙` 一键录键修改）：
  1. **划词快取**：在任意软件（企业微信、浏览器、文档等）选中文字后按热键，直接进入确认框。
  2. **离线截图 OCR**：用 `Win+Shift+S` / 微信截图 / 复制任意图片后，按热键或点 `📷`，调用 **Windows 内置离线 OCR** 秒速提字。
  3. **快速唤起**：未选中内容时按热键直接唤出并聚焦输入框。
- **大模型自动总结（`✨`）**：
  - 在 `⚙` 中配置任意 OpenAI 兼容接口（DeepSeek、通义千问、Kimi、OpenAI、本地 Ollama 等）。
  - 自动以「第一人称接收者」视角把一大段需求/聊天消息总结为简短待办，同时保留原文和链接，点击条目即可展开查看。
- **一键生成 AI 工作总结（`↓`）**：
  - 支持按 `## YYYY-MM-DD` 日期分组导出原始待办，更支持**✨ AI 工作总结**模式——把零散的流水账待办一键升维成结构化、结果导向、不编造事实的职场周报/日报直接导出 `.md`！

| 零散待办记录 | 一键生成的 AI 工作总结 |
| :---: | :---: |
| ![零散待办](docs/demo-todos-zh.png) | ![AI工作总结](docs/demo-summary-zh.png) |

- **定时提醒 + 小团子开合跳（`⏰`）**：
  - 每条待办可设任意提醒时间（支持 `+1分`、`+15分`、`明天 12:00`），到点时该条待办持续震动发亮，小团子直接跳到待办条上做**开合跳**提醒你！

<p align="center"><img src="docs/demo-reminder.png" width="280" alt="小团子开合跳定时提醒" /></p>
- **实用细节**：
  - 顶部极简三按钮（`📷`、`⋯`、`—`），待办操作悬停浮现，阅读零干扰。
  - 支持自由缩放与 `↺` 一键还原、双击原地编辑、已完成区日期筛选 + 模糊搜索、内置中英文切换与使用指南。

### 本地运行与打包

**环境要求**：Node.js 18+、Rust 工具链、Windows 10/11（系统自带 WebView2 及中文 OCR 语言包）。

```bash
npm install
npm run tauri dev      # 启动开发预览
npm run tauri build    # 打包独立安装包（约 5–10 MB）
```
