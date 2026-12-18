# 峡谷衣橱 · Rift Wardrobe

> 选好英雄，也选好出场的样子。

面向 Windows 国服英雄联盟的本地桌面助手，基于 **Tauri 2 + Rust + TypeScript** 构建。在不注入进程、不读写游戏内存、不修改游戏文件且不解锁未拥有皮肤的前提下，提供选人期皮肤预览与切换、召唤师战绩分析、多模式官方英雄榜及后台自动接受对局。

---

## 核心功能

- **沉浸式皮肤衣橱**：选人阶段自动识别当前英雄与可用皮肤，支持原画预览、一键换肤、手动随机（快捷键 `R`）、按名称搜索（`/` 或 `Ctrl + F`）及本机收藏筛选。
- **召唤师档案与战绩分析**：登录后自动拉取头像、Riot ID、段位、资产统计及近 20 场对局数据，计算胜率、常用英雄/分路与七日趋势（自动剔除重开与无分路模式）。
- **多模式英雄榜与海克斯数据**：集成峡谷、海克斯大乱斗、极地大乱斗、经典模式四个官方英雄榜，支持按位置/段位/版本筛选，以及海克斯符文强度、技能加点、出装与最佳拍档查询。
- **后台自动接受对局**：支持 0–5 秒可配置延迟自动确认对局，由 Rust 后台状态机驱动，隐藏到系统托盘仍持续生效。
- **本地托盘驻留**：关闭窗口隐藏至系统托盘，支持开机自启、图片缓存清理与无抢焦交互。

---

## 工程与架构亮点

- **本地 LCU 协议安全通信**：基于 Rust `tokio`、`reqwest`、`tokio-tungstenite` 与 `rustls` 连接本地回环 LCU HTTP/WebSocket 接口；连接凭据仅驻留核心内存并做日志脱敏。
- **防误写一致性链路**：皮肤写入采用**单在途写操作 + 写前会话校验 + 写后回读确认（Read-After-Write）**，跨英雄或退出选人时自动丢弃旧响应，杜绝误写与假成功提示。
- **双端有界图片缓存与降级**：直接复用客户端 `/lol-game-data/assets/...` 资源，按可视区域按需加载并设内存缓存上限，支持 `uncenteredSplashPath → splashPath → 占位图` 多级回退，断线或切号自动失效。
- **状态机防重放与单模块降级**：自动接受仅在 `ReadyCheck` / `InProgress` / `playerResponse == None` 条件下触发，临时失败先重读状态再限次重试；战绩或榜单单接口异常时自动降级展示其余可用模块。

---

## 技术栈与目录结构

| 层级 | 技术 |
| :--- | :--- |
| 桌面容器与核心 | Tauri 2、Rust（Tokio、Reqwest、Tokio-Tungstenite、Rustls、Rusqlite） |
| 前端界面 | TypeScript、Vite、原生模块化视图（零重型前端框架） |
| 数据与配置 | SQLite（静态内嵌）、本机 JSON 配置与内存有界缓存 |
| 系统集成 | Windows Tray、WebView2、`windows` / `winreg`、NSIS 安装包 |

```text
Rift-Wardrobe/
├── src-tauri/src/     # Rust 核心：LCU 通信、皮肤/战绩/榜单、后台自动化状态机与单元测试
├── ui/src/            # TypeScript 前端视图、服务封装与主题样式
├── src/               # CLI 只读诊断工具（doctor / status / watch）
├── test/              # Node 自动化测试
└── docs/              # 官方英雄榜与海克斯数据接口口径说明
```

---

## 快速开始

### 环境要求

- Windows 10 / 11（已安装 Edge WebView2 Runtime）
- Node.js ≥ 20
- Rust stable（`x86_64-pc-windows-msvc`）与 Visual Studio C++ Build Tools

### 开发与构建

```powershell
# 安装依赖
npm install

# 启动完整桌面端开发模式（需先登录国服客户端）
npm run desktop:dev

# 客户端连接只读诊断
npm run doctor

# 构建 Windows NSIS 安装包
npm run desktop:build
```

### 测试验证

```powershell
# 前端与工具脚本测试
npm test
npm run ui:build

# Rust 核心单元测试（解析、账号切换、异常降级与自动化状态机）
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

---

## 相关文档

- [官方英雄榜接入说明](./docs/OFFICIAL_RANKINGS.md)
- [海克斯数据接入说明](./docs/HEXTECH_DATA.md)
- [第三方许可声明](./THIRD_PARTY_NOTICES.md)
