# CopyPilot

CopyPilot 是一个基于 Tauri 2 的桌面小工具，用于监听剪贴板内容。当检测到链接时，应用会在屏幕顶部显示一个类似“灵动岛”的悬浮提示，点击提示即可用系统默认浏览器打开该链接。

## 功能

- 自动监听剪贴板文本变化
- 识别 `http://`、`https://`、`www.` 以及常见域名路径格式的链接
- 检测到链接后显示置顶悬浮提示
- 点击提示打开链接
- 系统托盘菜单支持暂停监听、打开设置和退出应用
- 支持设置提示自动隐藏时间

## 技术栈

- Tauri 2
- Rust
- HTML / CSS / JavaScript
- `arboard`：剪贴板读取
- `regex`：链接识别
- `open`：调用系统默认程序打开链接

## 环境要求

- Node.js
- npm
- Rust 工具链
- Tauri 2 所需的系统依赖
- Windows 上需要 WebView2 Runtime

## 安装依赖

```bash
npm install
```

## 开发运行

```bash
npm run dev
```

应用启动后会常驻系统托盘，并开始监听剪贴板。复制链接后，屏幕顶部会出现提示条。

## 构建

```bash
npm run build
```

构建产物位于：

```text
src-tauri/target/release/
```

安装包产物通常位于：

```text
src-tauri/target/release/bundle/
```

## 项目结构

```text
.
├── package.json
├── src/
│   ├── index.html
│   ├── main.js
│   └── styles.css
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   ├── icons/
│   └── src/
│       └── main.rs
└── scripts/
    └── generate_copypilot_icon.py
```

## 主要逻辑

- `src-tauri/src/main.rs`：启动 Tauri 应用、创建托盘菜单、监听剪贴板、识别链接并向前端发送事件。
- `src/main.js`：接收链接检测事件，显示悬浮提示，处理点击打开链接和设置面板交互。
- `src/styles.css`：悬浮提示和设置面板样式。
- `src-tauri/tauri.conf.json`：窗口尺寸、透明窗口、置顶、打包图标等 Tauri 配置。

## 常用命令

```bash
npm run tauri
npm run dev
npm run build
```

## 说明

当前应用窗口配置为透明、无边框、置顶、默认隐藏，并跳过任务栏显示。用户主要通过系统托盘菜单与应用交互。
