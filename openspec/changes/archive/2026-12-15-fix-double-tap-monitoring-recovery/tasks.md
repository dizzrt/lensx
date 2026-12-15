# Tasks

## 1. 原生授权、复查与监听恢复

- [x] 1.1 在 `src-tauri/src/launcher_shortcuts/` 分离可注入的授权检查、授权请求和固定输入监控设置跳转。用 Cargo 模拟结果覆盖已授权跳过请求、请求返回后仍无权限、请求回执与复查不一致、打开成功或失败、平台不支持，断言无真实系统交互。
- [x] 1.2 在原有授权命令和新复查路径复用会话与监听判断。扩展 `workspace_notifications.rs` 和 `monitor_tests.rs` 测试，验证状态未变仍返回结果，检查不弹窗，失权撤销执行资格，安全输入、锁屏、重试等待、建立失败与观察线程停止均不误报生效，健康监听不重复建立。
- [x] 1.3 在 `service/tests.rs` 等现有测试中验证监听恢复。覆盖普通唤出组合键配合两个功能双击、唯一唤出双击、目标不可用、检查中切换绑定或撤权，断言未写入配置、修订号不变、旧输入不重放、新手势各执行一次且窗口可恢复。
- [x] 1.4 实现固定目标跳转和无弹窗复查命令，保留原请求命令的快照返回契约。以 Rust 测试验证调用方和前台校验、相关绑定与录制条件、并发互斥、失败后释放、外部调用不占用服务锁，以及安全错误和回执。
- [x] 1.5 同步 `src-tauri/command_inventory.rs` 与 `src-tauri/src/lib.rs` 两个配置分支。扩展 `tests/host-window-permissions.test.ts`，验证命令清单与注册一致，固定目标不可由调用方替换，分离窗口、插件和通用 opener 权限未扩大。
- [x] 1.6 同步 `docs/en/architecture/overview.md` 和 `docs/zh/architecture/overview.md`。对照上述测试核实请求、复查、观察线程、手势和窗口恢复各自的职责及限制。

## 2. 受信设置页的反馈和恢复操作

- [x] 2.1 更新 `src/app/shortcuts/` 下的类型、桌面适配器、不可用实现与测试替身。在 `tests/launcher-shortcuts.test.ts` 验证命令和参数、快照与跳转回执校验、畸形响应、失败脱敏和不可用环境。
- [x] 2.2 在 `ShortcutSettings.tsx` 按已确认绑定分组，补齐 `en-US`、`zh-CN` 文案。用 `tests/launcher-shortcuts-ui.test.tsx` 验证仅功能组需要授权、两组共享进度、唯一唤出双击故障、监听不可用、目标不可用、无绑定和仅草稿的显示与操作。
- [x] 2.3 为申请、打开输入监控设置、重新检查提供独立于保存的进度和结果。用 Rstest 验证无弹窗且状态未变、已开开关仍无效的恢复指引、跳转结果和手动路径、失败重试、防重复、保留冲突与编辑错误，以及双语、明暗主题、键盘焦点和辅助技术反馈。
- [x] 2.4 在进入、返回和重新可见时合并静默复查，结合状态订阅和操作序号处理更新。用快捷键及 `tests/host-settings-ui.test.tsx` 测试验证无事件返回、先待恢复再生效、迟到成功和错误、移除绑定、切页卸载、普通草稿保留、录制失焦撤销，确保无重复订阅、授权或抢焦。
- [x] 2.5 同步 `docs/en/development/frontend-guidelines.md` 和 `docs/zh/development/frontend-guidelines.md`。对照前端测试检查各状态可见的动作、恢复结果、文案与焦点规则一致。

## 3. 打包与故障恢复说明

- [x] 3.1 在 `docs/en/development/getting-started.md` 和 `docs/zh/development/getting-started.md` 写明跨版本交付的稳定签名与 Bundle ID 要求、Ad Hoc 的限制、系统开关开启但未获权时如何重开、仅重新添加当前应用并复查。核对两种语言路径及步骤一致，现有本地构建命令、签名配置和 CI 不变。
- [x] 3.2 同步 `docs/en/development/validation.md` 和 `docs/zh/development/validation.md`。逐项核对模拟系统结果、监听恢复、设置反馈与命令权限测试，明确无法据此证明真实弹窗、设置定位或升级后的授权延续。

## 4. 最终验证与归档准备

- [x] 4.1 运行 `pnpm run gate -- launcher-shortcuts` 与 `pnpm run gate -- plugin-detached-windows`，分别记录快捷键与命令权限覆盖结果。只允许确定性验证，不引入浏览器、真实 WebView、GUI 应用、Launch Services、原生交互工具、截图、像素、视觉基线或目标环境性能阶段，也不设可选或手工兼容 Gate。
- [x] 4.2 运行 `pnpm run test`、`pnpm run check`、`pnpm run typecheck`、`pnpm run build`，分别记录前端与工作区测试、格式与静态分析、类型和生产构建结果。
- [x] 4.3 运行 `pnpm run src-tauri:format:check`、`pnpm run src-tauri:test`、`pnpm run src-tauri:check`、`pnpm run src-tauri:build` 和 `cargo test --release --manifest-path src-tauri/Cargo.toml --lib release_setup`，记录 Rust 格式、测试、静态检查、构建和发布模式初始化结果。
- [x] 4.4 按项目验证清单在等效干净环境运行 `pnpm run gate -- ci-lensx`、`pnpm run gate -- ci-plugins`，核对保留的打包、检查、tarball 和纯 CLI 消费者验证覆盖，分别记录与专项 Gate 和全工作区命令的结果。
- [x] 4.5 同步和归档前扫描根清单、CI、维护文档及规格中的变更专用入口、旧别名、直接列出测试文件的 Rstest 脚本、递归检查和过时调度器引用。核对现有 Gate 与 Generate 标识，移除本次临时入口，运行 `openspec validate fix-double-tap-monitoring-recovery --strict` 和 `git diff --check`。
- [x] 4.6 归档准备时先将最终接受的两份增量规格同步到对应英文稳定规格，再按 `docs/en/development/project-workflow.md` 复核变更范围内的治理和文档。检查实现、测试、规格、双语文档、索引和链接，修复前后分别判定是否触发项目级审计，触发时完成审计。把检查范围、实际路径、触发判断、结论、依据、更新路径和验证结果记入本文件，未更新也要说明原因。
- [x] 4.7 核实同步后的中英文语义和链接，运行 `openspec validate --all --strict` 与 `git diff --check`。修复本次引入的所有警告和错误，重跑失败命令和完整最终验证集，记录实际结果。存在未解决的范围内问题时不得标记为可归档。

### 验证与审计记录

- 1.1　`cargo test --manifest-path src-tauri/Cargo.toml --lib launcher_shortcuts::monitor_access` 通过 2 项。模拟授权检查、请求回执和设置跳转，不调用真实系统交互。
- 1.2　`cargo test --manifest-path src-tauri/Cargo.toml --lib launcher_shortcuts` 通过 100 项，覆盖权限复查、瞬时失权、会话中断、资源重建与过期双击。
- 1.3　`cargo test --manifest-path src-tauri/Cargo.toml --lib launcher_shortcuts::service::tests::` 通过 44 项，包括只读配置保护、双功能目标、修改唯一绑定、撤权后仅丢弃待交付双击。
- 1.4　`cargo test --manifest-path src-tauri/Cargo.toml --lib launcher_shortcuts` 通过 102 项。验证主窗口与前台检查、录制限制、锁释放、操作互斥、失败重试及安全回执。
- 1.5　`node_modules/.bin/rstest run tests/host-window-permissions.test.ts tests/launcher-shortcuts.test.ts tests/messages.test.ts` 通过 26 项，覆盖两套 handler、无目标参数和分离窗口权限。
- 1.6　对照观察线程、复查和命令权限测试，核对 `docs/{en,zh}/architecture/overview.md` 共享的主窗口、权限、监听生效和旧手势处理规则，`git diff --check -- docs` 通过。
- 2.1　`node_modules/.bin/rstest run tests/launcher-shortcuts.test.ts` 通过 18 项，覆盖三种无参数命令、回执和快照、错误脱敏及不可用实现。包含适配器和两份测试的 Biome 检查通过。
- 2.2　`node_modules/.bin/rstest run tests/launcher-shortcuts-ui.test.tsx tests/host-settings-ui.test.tsx` 通过 102 项。覆盖仅功能异常、双分组、目标不可用和无绑定。
- 2.3　同轮 102 项设置测试覆盖无弹窗、复查不变、手动路径、跳转失败、防重、冲突保留、两种语言和主题、焦点及读屏。`tests/messages.test.ts` 也通过。
- 2.4　上述测试覆盖静默检查、重新进入、重复信号合并、录制失焦、保留草稿和旧响应。补测发现并修复过期跳转错误和原状态健康时复查失败无重试的问题，完整复跑两份设置测试均通过。
- 2.5　对照实际操作、结果文案、事件与焦点测试，核对 `docs/{en,zh}/development/frontend-guidelines.md` 的行内原因、分组和复查规则，`git diff --check -- docs` 通过。
- 3.1　核对 `docs/{en,zh}/development/getting-started.md` 的签名限制、系统路径和重新授权步骤。`package.json`、Tauri 配置和 `.github/workflows/` 均无改动。
- 3.2　核对 `docs/{en,zh}/development/validation.md` 的模拟、主窗口命令、UI 及系统验证边界。实际 Gate 覆盖见 4.1。
- 4.1　`pnpm run gate -- launcher-shortcuts` 和 `pnpm run gate -- plugin-detached-windows` 全部通过。前者 54 个步骤含 149 项前端快捷键相关测试和 104 项原生快捷键测试，后者 101 个步骤含命令清单与分离权限。首次插件 UI 离线打包缺少 Tiptap 缓存，使用独立临时消费者禁用安装脚本补齐后原命令通过。未放宽离线检查，未接入系统弹窗或真实 GUI。
- 4.2　在比对过改动文件的独立源码副本中，`pnpm run test` 全工作区 160 个测试文件、1,777 项通过，无跳过。`pnpm run check`、`pnpm run typecheck` 和 `pnpm run build` 通过。首轮 Biome 提示新增竞态测试排版，已格式化并重跑。最终设置页、Host 设置和语言资源专项共 112 项通过。
- 4.3　`pnpm run src-tauri:format:check`、`pnpm run src-tauri:test`（533 项）、`pnpm run src-tauri:check`、`pnpm run src-tauri:build`、`cargo test --release --manifest-path src-tauri/Cargo.toml --lib release_setup`（3 项）最终均通过。补测了同一轮监听重建与同修订延迟通知，不让旧双击或旧状态跨恢复生效。
- 4.4　基线与改动副本首次均因分离窗口测试依赖未构建的 SDK 而在测试类型检查失败。经用户确认，`scripts/validation/catalog.ts` 把 SDK 纳入现有构建顺序，`tests/validation-governance.test.ts` 检查顺序及去重，未改工作流。两份注册表与治理测试 46 项通过。全新源码副本无预建产物，执行 `pnpm install --frozen-lockfile --ignore-scripts --offline` 后顺序运行 `pnpm run gate -- ci-lensx`、`pnpm run gate -- ci-plugins` 均通过，覆盖两个官方插件。补齐 Contract 构建及临时消费者离线缓存后，`pnpm run gate -- plugin-developer-cli` 通过，覆盖源安装、tarball、两种模板的打包和检查。
- 4.5　同步前扫描 `package.json`、`.github/workflows/`、`docs/en/`、`docs/zh/` 与 `openspec/specs/` 共 97 个文件，按现有注册表核对 197 处 Gate 和 Generate 命令，未发现本次变更专用命令、旧别名、直接测试列表脚本、递归检查或废弃的调度入口。未新增临时验证入口。`openspec validate fix-double-tap-monitoring-recovery --strict` 与 `git diff --check` 通过。
- 4.6　已将本变更的两份增量同步到英文稳定规格。`openspec/specs/host-settings/spec.md` 新增 3 条要求、11 个场景，`openspec/specs/launcher-shortcuts/spec.md` 新增 2 条要求、10 个场景。逐项对照原有内容、增量和实际结果，保留原有要求与顺序。`openspec validate --specs` 通过 46 项。
  - 范围审计覆盖本变更的 proposal、design、specs、tasks，`src-tauri/src/launcher_shortcuts/`、`src-tauri/command_inventory.rs`、`src-tauri/src/lib.rs`、`src/app/shortcuts/`、`src/app/pages/Shortcut{Settings,MonitorRecovery}.tsx`、`src/app/i18n/messages/`、`src/styles/global.less`，以及对应 Cargo、Rstest 与权限测试。另核对 `launcher-window-lifecycle` 原有隐藏、修复和焦点约束，窗口契约没有变化。
  - 已同步 `docs/en/` 与 `docs/zh/` 下的 `architecture/overview.md`、`development/frontend-guidelines.md`、`development/getting-started.md`、`development/validation.md` 和 `development/continuous-integration.md`。架构分工、用户恢复路径、签名限制、无障碍、验证边界和 SDK 准备顺序与实现及测试相符。现有两份 `index.md` 已链接全部受影响文档，无需改动。
  - 按 `docs/en/development/project-workflow.md`、`docs/AGENTS.md`、根 `AGENTS.md`、`govern-spec.yaml` 和 `openspec/config.yaml` 复核。修复前后均未触发项目级审计。Gate 修复只补齐既有 `repository-continuous-integration` 规定的构建依赖，未变更治理入口、语言、索引、目录结构、生成集成或临时目录规则。四个临时目录仍被忽略且未跟踪文件。归档前应再按最终接受范围复核。
- 4.7　同步后核对 48 个文档文件的双语路径、10 个改动文档和两个索引的标题结构、64 处本地链接与锚点及中英文内容，复扫命令无异常。`openspec validate --all --strict` 通过 47 项，`git diff --check` 及新文件空白检查通过。4.1–4.4 已在修正后全量重跑，未发现新增警告或错误。系统弹窗、跳转落点及真实跨版本授权未作实机断言。变更保持活动状态。

### 2026-12-15 归档复核

- 重新核对 proposal、design、两份增量和任务记录。对照 `openspec/specs/host-settings/spec.md` 的 3 条新增要求、11 个场景与 `openspec/specs/launcher-shortcuts/spec.md` 的 2 条新增要求、10 个场景，英文要求已覆盖全部增量。两份稳定规格均保留原有标题、Purpose 和全部既有要求，无需重复写入。`openspec validate --specs` 通过 46 项。
- 复核 4.6 所列代码、测试和文档。重点检查 `src-tauri/src/launcher_shortcuts/{monitor_access,workspace_notifications,service}.rs` 的授权、失权和旧输入处理，命令清单、两套注册及主窗口权限，以及设置页分组、错误反馈、焦点和同修订号响应。行为与两份规格及 `launcher-window-lifecycle` 的窗口恢复约束一致。
- 更新 `docs/en/architecture/overview.md` 和 `docs/zh/architecture/overview.md`，澄清静默复查发现失权时暂停双击，系统授权保持不变。其余四对开发文档和两份索引已涵盖现有操作、限制与验证方式。核对两种语言共 48 个文档的对应路径、10 个受影响文档和两个索引的标题层级与 64 处本地链接（含 16 处锚点），以及设计到提案的相对链接，均通过。
- 按项目工作流复核，修订前后均未触发项目级审计。上述修订只澄清已有架构说明，`scripts/validation/catalog.ts` 与 `tests/validation-governance.test.ts` 仍遵循 `repository-continuous-integration` 的依赖准备要求。治理文件、目录与索引、语言对应关系、生成集成和临时目录规则均未改变。复查 4.5 所列 97 个文件，对照 `pnpm run gate -- --list` 与 `pnpm run generate -- --list` 核实 197 处引用，无过时入口。
- 本轮执行 `node_modules/.bin/rstest run tests/launcher-shortcuts-ui.test.tsx tests/host-settings-ui.test.tsx tests/launcher-shortcuts.test.ts tests/host-window-permissions.test.ts tests/messages.test.ts tests/validation-governance.test.ts` 通过 148 项，`cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` 通过，`cargo test --manifest-path src-tauri/Cargo.toml --lib launcher_shortcuts` 通过 104 项。`openspec validate fix-double-tap-monitoring-recovery --strict`、`openspec validate --all --strict`（47 项）、`git diff --check` 和未跟踪文件空白检查通过。归档复核未改产品代码，完整构建与 CI Gate 沿用 4.1–4.4 的记录。无未解决的范围内问题，实机验证边界同 4.7。
