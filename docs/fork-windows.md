# 叠号 Xhui Windows 开发

本项目基于 [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)，保留原项目的 [Apache-2.0 许可证](../LICENSE) 与版权声明。Windows 分支版的修改包括应用和安装标识、Cue 回调、应用内更新源及编译发布。安装包从 [Fork 的 Releases](https://github.com/xhui999w/multi-agent-account-manager/releases) 获取。

| 项目 | Windows 分支版 |
| --- | --- |
| 应用名称 | 叠号 Xhui |
| 应用标识 | `com.xhui999w.diehao` |
| 默认安装目录 | `%LOCALAPPDATA%\Diehao-Xhui` |
| 账号、聊天和登录态 | `%APPDATA%\com.xhui999w.diehao` |
| 主窗口 WebView2 本地数据 | `%LOCALAPPDATA%\com.xhui999w.diehao` |
| Cue 登录 | 在系统浏览器登录后，在应用内粘贴凭据 |
| 默认呼出 / 隐藏 | `Ctrl+Alt+Shift+M` |
| 电脑控制急停 | `Ctrl+Alt+Shift+Esc` |

Cue 的授权页只接受固定的回调协议。Windows 分支版沿用已有的手动登录方式，以保留原版的系统回调处理器。

## 构建 Windows x64 安装包

准备 Node.js 22.13+、当前稳定版 Rust MSVC 工具链、Visual Studio C++ Build Tools、Windows SDK 和 WebView2 Runtime。在仓库根目录运行：

```powershell
npm ci
node scripts/fetch-sing-box.mjs --targets x86_64-pc-windows-msvc
npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis --config src-tauri/tauri.desktop.conf.json --ci -- --locked
```

安装包位于 `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`。应用与安装包自带原项目许可证，安装包也包含随附 sing-box 的许可证和源码地址。

## 合并上游改良

首次克隆 Fork 后，用 `git remote add upstream https://github.com/ldjx7/multi-agent-account-manager.git` 设置上游。已经配置 `upstream` 的工作区直接从拉取开始：

```powershell
git fetch upstream --no-tags
git switch main
git pull --ff-only origin main
git merge upstream/main
```

请先提交手头改动。若双方修改了同一处，解决冲突后提交，重新编译并测试，再执行 `git push origin main`。Fork 的 `main` 保留你的提交，后续仍可继续合并上游更新。

## 自动编译与发布

推送 `main` 或手动运行 **DieHao Xhui Windows** 会生成 Windows x64 安装包。要发布版本，更新 `src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`package.json` 和 `package-lock.json` 中对应的版本号，提交并推送，再为该提交推送同版本的 `diehao-vX.Y.Z` 标签。标签构建成功后自动发布安装包及含 SHA-256 的 `latest.json`。分支版应用内更新读取这份清单。发布标签使用 `diehao-v` 前缀，避免触发原项目的四端与 Docker 发布工作流。
