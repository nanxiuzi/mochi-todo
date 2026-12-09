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
- **Resizable & Convenient**:
  - Drag edges to resize for reading long details; click `↺` to reset to `300×460`.
  - Inline edit (double-click or `✎`), translucency toggle (`◐`), and Markdown export grouped by date (`## YYYY-MM-DD`) with date filter & folder picker (`↓`).
  - Built-in **Chinese / English** UI toggle in `⚙`.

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
- **实用细节**：
  - 窗口可自由拉宽拉高查看详情，顶部 `↺` 一键还原 `300×460`。
  - 支持双击或点 `✎` 原地编辑、半透明模式（`◐`）、按日期筛选并按 `## YYYY-MM-DD` 分组导出 Markdown（支持选目录，`↓`）。
  - 内置 **中文 / English** 一键切换（`⚙` 设置面板顶部）。

### 本地运行与打包

**环境要求**：Node.js 18+、Rust 工具链、Windows 10/11（系统自带 WebView2 及中文 OCR 语言包）。

```bash
npm install
npm run tauri dev      # 启动开发预览
npm run tauri build    # 打包独立安装包（约 5–10 MB）
```
