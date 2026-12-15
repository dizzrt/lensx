# 开发入门

## 环境要求

- Node.js `>=24 <25`
- pnpm `>=11 <12`
- 当前版本的 Rust 工具链
- Tauri 2 对当前平台要求的系统依赖

确认 JavaScript 工具链：

```bash
node --version
pnpm --version
```

确认 Rust 工具链：

```bash
rustc --version
cargo --version
```

## 安装

```bash
pnpm install
```

仓库使用 `package.json` 中声明的包管理器版本。不要使用其他包管理器生成 lockfile 变更。

## 开发模式

启动前端开发服务器：

```bash
pnpm run dev
```

这是独立前端入口，不负责完整桌面进程编排。它优先使用 `40755`；该端口被占用时，
Rsbuild 可以持有另一个可用本地端口。

通过统一启动器启动完整桌面应用：

```bash
pnpm run app:dev
```

`development-launcher` 会先启动并持有唯一的 Rsbuild server，再创建 Tauri child。它通过
内存中的 Tauri config merge 传入实际 `http://localhost:<port>/` target，并禁用配置中的
重复 `beforeDevCommand`；它只转发一次 `SIGINT` 或 `SIGTERM`，且会在 Tauri 退出或失败时
关闭 server。Rsbuild listen 失败时不会启动 Tauri；Tauri 无法启动时会关闭 server，并返回
有界的非零诊断。直接运行 Tauri CLI 会绕过这套 ownership 与 cleanup，因此不是维护中的
完整桌面开发入口。

如需启用 Plugin Development Mode feature，请使用专用命令。它复用相同启动器，只增加已有
frontend capability、Rust feature 与 Host-private startup root：

```bash
pnpm run dev:plugin-development-mode
```

预览前端生产构建：

```bash
pnpm run build
pnpm run preview
```

构建桌面安装包：

```bash
pnpm exec tauri build
```

最终交付的 lensX 桌面安装包、插件 `.lxp` 文件及配套交付文件统一放在仓库根目录的
`.release/` 中，该目录由 Git 忽略。Tauri 先将安装包写入其原生构建目录，构建成功后
再收集最终产物。从仓库根目录执行以下命令，可收集当前 macOS Apple Silicon 构建
及两个官方插件：

```bash
mkdir -p .release
ditto src-tauri/target/release/bundle/macos/lensx.app .release/lensx.app
cp src-tauri/target/release/bundle/dmg/lensx_0.1.0_aarch64.dmg .release/
node packages/plugin-cli/bin/lensx-plugin.mjs pack --project plugins/config-lens --no-build --output .release/dev.lensx.config-lens-0.1.0.lxp
node packages/plugin-cli/bin/lensx-plugin.mjs pack --project plugins/translation --no-build --output .release/dev.lensx.translation-0.1.0.lxp
```

版本或架构不同时，文件名使用实际值。`--no-build` 使用 Tauri 的 workspace 构建 hook
刚生成的插件构建。编译中间产物保留在常规构建目录。公共插件 CLI 仍支持其普通默认
输出；本仓库交付时通过显式 `--output` 指向 `.release/`。

### macOS 签名与输入监控

向同一批用户交付升级版本时，保持 Bundle ID（`com.dizzrt.lensx`）不变，并使用跨版本
指定要求（designated requirements）兼容的签名身份。Ad Hoc 签名可能使 macOS 的隐私授权
只适用于特定构建。即使旧条目仍显示开启，用户也可能需要为新副本重新授权。参见
[Apple 的代码签名要求](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)。
本地构建仍使用上面的命令。

已保存的双击提示需要授权时，打开**系统设置 → 隐私与安全 → 输入监控**，为实际运行的
lensX 开启权限。如果开关已经打开，先用 `Cmd+Q` 完全退出 lensX 并重开。仍无效时再次退出，
用 `−` 仅移除旧的 lensX 条目，用 `+` 添加当前使用的应用（例如 `/Applications/lensx.app`），
开启权限并按系统提示重启应用。返回 lensX 的**设置 → 快捷键**，若警告仍在，点击**重新检查**。
无需重新创建绑定。如果提示输入监听暂时不可用，先离开密码输入框并重新检查，再考虑是否需要更改权限。

## 仓库目录

- `src/` — React 和 TypeScript 前端源码。
- `tests/` — 前端和 DOM 相关测试。
- `src-tauri/` — Rust 与 Tauri 桌面源码和配置。
- `packages/plugin-contract` — 公共 Manifest Contract package。
- `packages/*` — 其他包含 package manifest 时纳入 workspace 的公共 package。
- `plugins/*` — 存在时纳入 workspace 的官方插件 package。
- `examples/plugins/*` — 存在时纳入 workspace 的示例插件 package。
- `examples/plugin-contract-consumer` — 非 workspace 的外部 tarball 消费示例。
- `public/` 与 `static/` — 前端资源和 HTML 输入。
- `docs/en/` — 规范英文实现与架构文档。
- `docs/zh/` — 与之对应的简体中文文档。
- `openspec/specs/` — 稳定能力需求（存在时）。
- `openspec/changes/` — 提议中和进行中的变更。

根应用仍是 private workspace package。在受支持的成员位置新增 package 前，请阅读
[插件 Workspace](plugin-workspace.md)。

## 第一次贡献

1. 阅读 `AGENTS.md`。
2. 从 `docs/en/index.md` 开始。
3. 检查相关稳定 spec 和活动 change。
4. 确认当前代码路径和已有测试。
5. 在实现重要行为、架构或契约变更前使用 OpenSpec。
6. 随实现一起更新测试和两个语言版本的文档。
7. 执行 `validation.md` 中描述的必需验证。

## 环境问题排查

如果已经安装的可执行文件无法从 `PATH` 找到，在重试前加载交互式 shell 配置：

```bash
source ~/.zshrc
```

不要用机器特有的假设替代已经声明的 Node、pnpm 或 Rust 工具链要求。
