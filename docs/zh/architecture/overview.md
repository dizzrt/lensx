# 架构概览

## 文档状态

本文定义 lensX 持续维护的架构方向，并记录仓库当前具备的基础。架构方向不代表相关能力已经交付；
源码、测试和稳定 spec 共同决定已经实现的行为。

## 产品目标

lensX 是一款轻量级桌面效率启动器，其设计重点包括：

- 快速全局呼出；
- 键盘优先交互；
- 较低的常驻资源占用；
- 本地优先的工作流；
- 明确、安全的扩展边界；
- 在支持的桌面平台上提供可预测的行为。

## 当前基础

仓库目前提供：

- 由 Rust 支持的 Tauri 2 桌面应用运行时；
- 使用 Rsbuild 和 Rspack 构建的 React 与 TypeScript 前端；
- 作为前端 UI 和样式基础的 Semi Design、UnoCSS 与 Less；
- 带有统一 locale、主题、Semi Design 和渲染错误边界的产品自有 React App Shell；
- 由 Rust 统一拥有显示、隐藏、切换、全局快捷键、关闭与失焦行为的紧凑原生 launcher
  窗口；
- 框架无关的 TypeScript launcher action 核心，包含经过校验的 descriptor、Host 所有的
  registry、dispatcher，以及内建的隐藏和设置 action；
- 基于不可变 registry snapshot 的确定性 launcher action 搜索，包含跨语言标题/关键词匹配，
  以及可访问、键盘优先的四列结果网格；
- Host 私有 Plugin surface 投影协调器，提供 provider-scoped Page/Action 原子替换、
  revision-aware 资格判断和 fail-closed 生命周期处理；
- Rust 所有的 scoped Plugin Resource Service，通过 per-generation 隔离 browser authority、严格
  host/path binding、package-relative path、固定 MIME、no-store response 与 generation-bound
  撤销提供当前 managed payload；
- macOS-only frame-aware WKWebView navigation policy，提供完全分离的 Host/descendant document
  allowlist、idle 的进程内 target lease、main-only Tauri initialization，以及独立的
  new-window/download deny；
- 每个所属窗口至多一个 current 原生 Plugin Child WebView，以及通过绑定真实原生来源的 bridge ingress 认证的独立
  Host 私有进程内 Runtime Session；
- 统一的 Host-owned Page Registry 与框架无关导航 service，用于受保护 Host Page 和声明式
  Plugin Page descriptor；
- 通过窄化 Rust/Tauri 边界持久化、并按当前 registry snapshot 解析的版本化最近使用与已固定
  Action 集合；
- 单窗口 Host 设置界面，包含持久化主题与语言偏好，本地插件管理和可配置快捷键；
- 公开的 `@lensx/plugin-contract@0.4.0` workspace package，提供受限的 Schema、类型、
  校验和规范化 exports，并通过真实 package tarball 验证；
- Rstest、Testing Library、TypeScript 检查、Biome 和 Cargo 验证命令；
- 用于能力和架构变更的 OpenSpec 配置。

在相应源码和测试存在之前，不能把超出这些基础的产品能力描述为已经实现。

## 前端应用基座

`src/index.tsx` 是唯一的前端组合入口。它只导入一次 Semi Design 全局样式表和项目
`global.less` 入口，然后渲染 `HostWindowBootstrap`。Rust 从实际 WebView 派生可信角色；只有
main 加载 `AppBootstrap`、解析持久化偏好并创建全局应用服务。独立 root 使用已确认 snapshot
和位于原生标题栏下方的轻量内容 shell。角色探测失败不回退到 main。

`AppProviders` 在每个可信 Host document 中组合一次 locale、theme、Semi locale 和 error
boundary。只有 main 持有持久化与全局服务：

```mermaid
flowchart TD
  B["HostWindowBootstrap"] --> R{"原生确认的角色"}
  R -->|main| M["AppBootstrap · 持久化偏好"]
  M --> MP["AppProviders"] --> A["App · 全局服务"]
  R -->|detached| S["已确认窗口 snapshot"]
  S --> SP["AppProviders · 仅呈现"] --> H["独立 shell · 内容 slot"]
```

应用 locale 仅限 `en-US` 和 `zh-CN`，默认使用 `en-US`，并同时驱动应用 message、对应的
Semi Design 官方 locale pack 和 HTML `lang` 属性。英文 message 是规范源，两种 message 资源保持
相同的嵌套层次和叶子 key 集合。静态导入的资源位于 `src/app/i18n/messages/en-US.json` 和
`zh-CN.json`，应用通过点分隔路径查询叶子 message。共享的 `messages.schema.json` 镜像该层次，
固定允许和必需的 key、拒绝额外 key，并要求值为非空字符串。前端测试会依据该 schema 校验每个
locale，并比较完整叶子 key 集合。已确认的 locale 通过 Rust 偏好边界持久化，不跟随操作系统偏好。

应用主题仅限 `light` 和 `dark`，默认使用 `light`。主题 Provider 使用
`body[theme-mode="dark"]`，使挂载在 `body` 下的 Semi Design 内容（包括浮层）获得同一套 token，
并同步文档的 `color-scheme`。已确认的主题通过同一 Rust 偏好边界持久化，不跟随操作系统偏好。

`AppErrorBoundary` 隔离 Provider 根层以下的渲染失败。其本地化 Semi Design 降级界面保留当前
主题，并提供窗口重新加载操作，但不展示异常细节。事件处理器和异步错误需要显式错误状态，不属于此
渲染错误边界的捕获范围。

App Shell 根据本地 `activePage`、已解析 provider 和规范化查询推导 `home`、`search`、
`host_page` 或绑定身份的 `plugin_page` surface target。所有 target 共享同一顶部行和非交互
avatar 占位。`home` 保留 launcher 输入，并依次从已接受的 Action 集合渲染“最近使用”和“已固定”；
它不会用 registry 顺序或模拟数据补齐。当前已有 Pinned Action 只读展示：每张卡片仅提供主 Action，
固定、取消固定、菜单和替代管理入口仍待后续实现。“已固定”旁的本地化“全部”只是非交互占位。`search` 保留
同一输入，并在单一四列网格中显示最多八个真实启用的 Action 结果。`page` 用本地化的“所属方 / Action”
上下文条和可访问关闭图标替换输入，同时保留 avatar 占位。关闭页面会返回 `home` 并恢复输入焦点；
页面级错误边界会在内容失败时保留上下文条和关闭控件。

Recent、Pinned 和 Search 共用 Host 私有 `ActionTile` 展示：列宽决定方形交互边界，图标与单行
标题保持固定结构。纯字号适配 helper 与 DOM 测量 hook 根据完整本地化标题及可用宽度选择连续
`12–14px` 字号。CSS 拥有最终单行溢出处理；隐藏的完整文本测量随标题、locale、宽度和字体变化
失效，尺寸暂不可用时安全回退。这些度量只控制前端展示，不成为原生窗口尺寸。

Home 在两个集合间共用一份局部完整名称提示协调器；Search 拥有另一份，其键盘候选在既有输入框
保留焦点时跟随选中结果。pointer 候选优先，只有实际截断的标题才显示挂载于 `body` 的受控
Semi Tooltip。实例身份、测量和提示状态均为 React 临时展示事实，不增加 Registry、Dispatcher、
Rust/Tauri 或持久化契约。输入框的 active descendant、状态区关联、IME 优先级和执行路径仍保持
主导。适配、焦点、生命周期及确定性测试边界见
[Action 卡片指南](../development/frontend-guidelines.md#action-卡片展示)。

## Launcher 窗口生命周期

在 macOS 上，打包 bundle 声明 `LSUIElement=true`，Rust 会在 frame-aware setup 创建首个 Host
Window 前确认 `ActivationPolicy::Accessory`。因此运行中的 Launcher 没有 Dock tile 或普通应用
菜单栏，同时仍可被程序化激活。应用策略是启动前提：setter 或确认失败会在 Launcher lifecycle
listener、全局快捷键或 Plugin service 宣告就绪前终止 setup，绝不回退到 Regular 或 Prohibited。
非 macOS 启动行为保持不变。

Tauri 中带稳定 `main` 标签的 Window 以 `650×320` 逻辑像素启动，保持透明、置顶、
无系统边框、不可调大小且非全屏，硬边界为 `320×180..4096×4096`。Home、Search 和
Host Page 分别固定为 `650×320`、`650×480` 和 `650×600`，均不可调整。
macOS Window 还启用 `visibleOnAllWorkspaces`；原生 Window 创建后，Rust 会保留完整 AppKit
collection behavior 并合并 `FullScreenAuxiliary`。完整 parent Window 因而可以加入当前 Space，
并与其他应用的全屏 Window 共存且显示在其上方。这些 setter 仍是 Host-private，不会提供给 React、
Plugin Runtime message、公共 Host API 或 DOM measurement。

Manifest `0.4.0` 为每个规范化 plugin Page 提供有界 `presentation`。省略时为固定
`650×600`；显式值提供初始逻辑尺寸，并可允许用户通过系统边缘/角落调整。React
只发送带 Page 和 Page-attempt 身份的严格 tagged target；Rust 会对照 current Registration
复验，按当前 monitor work area 拟合尺寸和约束，并通过唯一可 rollback coordinator
执行转换。plugin message、DOM 测量、结果数量或 Runtime API 都不能选择原生 Window 呈现。

Surface 配置先读取实际原生 resizable 状态，再按顺序投递 guard、约束、尺寸和最终状态操作。
fixed→fixed 转换不投递 resizable setter。同一次操作根据 resizable 成功投递更新计划，
后续 guard 也考虑先前已投递但仍在途的 enable。在 macOS 上，Host 在主线程同步设置内容
尺寸和最小/最大约束，读回对应的 AppKit 内容属性后才提交尺寸。rollback 会重新读取实际状态并重申
完整的旧 target，包括最终 resizable 值，因为消息
投递可能先于原生执行，也可能在部分生效后失败。rollback 失败会使成功缓存失效，让重复 target
可以修复配置。不确定的 resizable 状态独立保留，紧急投递也失败时仍会强制下一次修复 guard。
安全的类型化错误标识读取、投递、约束、尺寸或 rollback 阶段；setter 返回不代表
已确认 AppKit 响应者恢复。

同版本 vendored `tao 0.35.3` 的 macOS resizable adapter 记录内部状态，在主线程跳过未变化的
style mask。必要样式变更保留实际响应者，只在其发生变化且仍属于同一 Window 时恢复；该 setter
不会切向初始化 Tao view、激活 Window 或恢复已移除的 Child。缺失或失效的响应者不被处理，
恢复遭拒时只提供有界开发诊断。原生 fullscreen 继续延期样式变更，并保存退出时使用的 resizable
状态。显式 show/页面关闭焦点和真正失焦隐藏仍由既有生命周期负责。补丁不改变公共 command、
插件权限、其他平台或无关 Tao setter。确定性策略/fake 测试和真实 adapter 编译验证状态与调用
边界；真实输入法候选框行为仍未实机验证。vendored 版本、补丁路径和文件 hash 由只读 dependency
drift Gate 检查，仅在审阅后通过其显式 Generate target 更新。

Rust 通过单一动作边界拥有全部 launcher 原生窗口操作：

- `show` 依次激活 macOS accessory 应用、恢复窗口、显示窗口、请求焦点、发送类型化激活事件，
  最后恢复同一个 current Plugin Child WebView presentation；
- `hide` 隐藏窗口，但不终止应用进程；
- `toggle` 读取当前可见性，并复用对应的 `show` 或 `hide` 路径。

动作边界通过 Tauri adapter 解析 `main` 窗口，并在失败时同时报告请求的动作和失败的原生操作阶段。
原生快捷键和窗口事件 handler 通过该边界路由动作，不会各自直接调用窗口 API。

官方 Tauri global-shortcut 插件注册已确认的配置。单一唤出 trigger 默认为 `Ctrl+Shift+Space`，
也可改为修饰键双击。独立 Rust 快捷键服务拥有该入口和 Action 绑定；切换唤出类型会停用旧入口。
一次物理按压最多产生一次调用。
普通唤出使用 Toggle；Action 绑定使用 Show 并进入当前共享 Action Dispatcher。
macOS Host 运行期间，已隐藏的首页或插件页在锁屏、睡眠和唤醒过程中保持隐藏。用户下次按普通
Launcher 快捷键时，首页恢复输入框，插件页恢复同一实例。例如，翻译页保留原文和译文，显窗不会发起
翻译请求。允许隐藏时，主窗口真实失焦仍先隐藏当前 Child，再隐藏父窗口。独立窗口失焦时保留内容，
关闭时只结束自身实例。

运行期快捷键修复沿用同一窗口动作边界。主线程在执行排队的修复显窗前，重新核对会话、配置、
当前故障和窗口可见性。一次持续故障最多成功显窗一次。已可见的窗口保留当前焦点，显窗失败可重试。
若缺少新的桌面应用激活证据，用户可通过 Finder 明确重新打开运行中的应用。在已知中断均已解除、
唯一 Launcher 入口仍需修复时，系统会显示原本隐藏的窗口，供用户修复或退出。

在 macOS 上，无装饰 launcher 不能依赖默认的“关闭窗口”菜单命令：其原生 `performClose:` selector
要求窗口具备 closable style，因此不会为这个无边框承载面产生 `CloseRequested`。只有在快捷键服务
和原生窗口 listener 初始化完成后，Host 才会用应用所有的菜单替换默认应用菜单；该菜单保留标准的应用、
编辑、显示、窗口、帮助以及 `Cmd+Q` 退出语义，同时移除所有 predefined Close Window accelerator。
恰好一个自定义“关闭窗口”项目持有应用内 `Cmd+W` accelerator，其稳定菜单 ID 会进入实际 key Window
的可信关闭边界：main 使用可恢复 `Hide`，独立窗口关闭自身实例。它不是全局快捷键，也不会影响其他应用中的 `Cmd+W`。如果快捷键服务或窗口 listener
初始化失败，Host 不会安装该自定义菜单；之后恢复入口的可用性由 Hide 边界检查，Quit 保持独立。如果菜单安装本身失败，Host 会记录
`hide` action 与 `install_menu` 操作阶段且不会终止进程，已经注册的恢复快捷键和原生生命周期 listener
仍然可用。

Accessory 模式保留应用菜单 command graph，但不显示菜单栏。唯一 application-local monitor
为配置的分离键（默认 `Cmd+D`）、`Cmd+W` 与 `Cmd+Q` 捕获真实前台目标。W 对 main 执行可恢复
Hide，对独立窗口执行精确实例 Close。Q 先拒绝新工作，在事件循环仍运行时清理全部捕获实例
及保留事务，再退出一次；Exit teardown 保留为最后保护。这些本地命令不进入全局注册。
monitor 防止菜单/重复事件二次执行，并在退出时释放。Launcher 入口已确认故障或迁移恢复未解决时，
main Hide 被禁用并保留可见修复与 Quit；独立窗口关闭不因此禁用。

标准编辑使用共享原生 responder 路径。启用 Tauri `unstable` 后，Host `main` WebView
和插件 WebView 都作为 `WindowChild` 创建。Wry 检查当前原生焦点并委托原事件，其同步
BOOL 不代表最终 Web 处理结果。当同一可见 key window 中的可见原生后代持有焦点时，
Tao 父视图将原 command selector 交给 NSView superclass。WebKit 随后可识别未处理命令
并回到自身正常事件路由，使既有菜单单次执行标准编辑 action。adapter 不增加菜单调用、
pending 队列、延迟目标、编辑按键表、插件例外或剪贴板权限。Tao 自身 raw-input 焦点与
保留 W/Q monitor 各自维持既有职责。Web 取消行为、外部插件兼容性和证据边界见
[原生编辑快捷键](plugin-child-webview-runtime.md#原生编辑快捷键)。

普通 Space 恢复与在其他应用的全屏 Space 上方恢复使用同一 action 路径。Accessory policy、完整原生
Window identity、collection behavior 或应用激活无法建立或确认时，系统会报告安全的 setup/action
operation，并在 success event 或独立 Child restore 之前停止相应转换。Launcher 保留上次位置与显示器；
跟随鼠标显示器或在多显示器间自动重新居中不属于该生命周期。

首次 Show 在 AppKit 启动回调返回后由主队列执行。普通 Show 在主窗口可见后请求焦点。
若 macOS 拒绝首次焦点请求，Host 保持已确认裁剪的窗口可见，并在原窗口与启动操作仍有效时
重试一次。后续窗口操作会取代这次重试。把插件移入其他窗口时，仍须确认目标窗口已获焦，
才能发布新的归属。

每次 `show` 成功后，Rust 向主 webview 发送 `launcher://activated`。其可序列化 payload 包含
`reason` 字段，值为 `startup`、`global_shortcut` 或 `programmatic` 之一，并使用 snake-case
序列化值。React 通过类型化桌面 adapter 接收该契约。launcher 输入在首次挂载时主动聚焦，并在每次
激活后重新聚焦。对应 hook 为当前事件源维护一个订阅，在事件源变化或组件卸载时释放 listener，并在
载荷格式错误或监听失败时输出诊断，而不破坏首次输入聚焦。每次激活还会使用当前查询和最新 registry
snapshot 刷新搜索，但不会填充、清除或执行 action。

`set_launcher_surface_mode` 根据 `main` 窗口当前显示的 Home、Search、Host Page
或插件 Page 应用逻辑内容尺寸、尺寸约束，并决定是否允许用户调整窗口大小。它接收可信主 WebView 的请求，
校验当前呈现意图与修订号，并在请求带有插件绑定时核验实例归属。

## Launcher Action 核心

launcher action 核心位于 `src/app/launcher/actions/`，属于可信 TypeScript 应用与领域层。
它不依赖 React、Semi Design 或 Tauri API。每个 action 都有经过校验、可序列化的
descriptor，其中包含稳定的命名空间 `action_id`、`owner_id`、本地化元数据、本地化默认
关键词、静态启用状态，以及可选且经过校验的 `{ kind: "host", token }` 展示图标。Host icon token
始终是可序列化 plain data，只能通过 Host icon resolver 解析；缺失或无法解析时使用稳定的通用
Action 图标。英文元数据是规范源，同时支持简体中文；缺少当前语言文本时回退到英文。

`LauncherActionRegistry` 是运行时已注册 launcher action 的唯一事实来源。注册过程在提交前校验并
规范化未知 descriptor 输入，拒绝重复 ID，并以原子方式应用批量注册。可信 provider 还可以在一次
转换中替换或注销其完整的 owner-scoped 批次；非法、重复或跨 owner 输入会保留完整调用前状态，且
不能触碰其他 provider 的 executor。公开查询和 snapshot 返回深度隔离的 descriptor 数据，绝不包含
executor 或 provider bookkeeping。snapshot 按 `action_id` 排序，使默认顺序不依赖 provider 加载顺序。

executor 保持由 Host 所有，只能由 `LauncherActionDispatcher` 解析。dispatch 返回明确成功结果，
或者类型化的 `action_not_found`、`action_unavailable`、`action_execution_failed` 结果。
executor 抛出、reject 或返回无效结果时会被隔离，不会通过公开契约暴露原生或框架对象。

默认 service 注册 `lensx.core.hide_launcher` 和 `lensx.core.open_settings`。两者的本地化
metadata 都来自规范应用 message 资源。隐藏 executor 通过类型化桌面 adapter 调用窄化的
`hide_launcher` Tauri command；设置 executor 通过框架无关的 `AppNavigationService` 请求固定
的 `lensx.core/settings` Host 目标。公开 descriptor 都不暴露 executor 或页面目标。

Host 私有 Plugin surface 投影协调器消费 Plugin Registration Desktop Adapter 的完整 snapshot 和同
revision detail。只有 enabled、registered、未 quarantine，并同时兼容 lensX 与 Host API 的插件才
具备资格。它把每个 Manifest Page 映射为稳定的
`(owner_id = plugin_id, page_id = 插件本地 Page ID)` 身份，并把每个 Manifest Action 映射为
owner `plugin_id` 和全局 ID
`<plugin_id>.<local_action_id>`，保留规范化的 Action 自有 metadata，并生成 Host-owned Page opener
executor。Manifest asset icon、Action target、publisher/source 声明和
`default_action_id` 排名都不会进入 descriptor。package-local icon 会被省略，从而使用现有通用
Action 图标。

投影按 Registration revision 串行收敛。过期 detail 结果会被丢弃；disabled、incompatible、
quarantined、degraded、已消失或无法验证的 provider 会 fail closed 注销。单个 provider 的失败只
影响该 owner，并且只产生有界安全诊断。对当前合格 revision，生产环境先提交完整 Page 批次，再发布
目标当前 available 的 Action；移除时先注销 Action，再注销 Page。Page 可用性来自当前健康、已启用且兼容的
Registration 与当前 descriptor。Manifest 0.4.0 拒绝旧 permission/grant 字段；Page 投影不读取
grant snapshot 或 permission service。

生产 launcher action service 在 React render 之外只创建一次，并允许在 App Shell 边界替换为
隔离的测试 service。Launcher action 搜索是 registry descriptor snapshot 的纯消费者。它使用
Unicode NFKC、不依赖界面语言的 `toLowerCase()`、去除首尾空白和 Unicode 空白折叠来规范化
查询及可搜索 metadata。搜索读取受支持的 `en-US`、`zh-CN` 映射中所有显式声明的标题及默认
关键词，不按界面语言筛选。每条文本保持独立字段；某语言缺失文本或关键词列表为空，不会遮蔽另一
语言的文本。每个查询 token 都必须命中同一 Action 的至少一个标题或关键词，不同 token 可以分别
命中不同语言或字段。描述仅用于展示，绝不参与匹配或计分。

固定的 exact、prefix 和 substring 权重对每个查询 token 只计入最佳匹配。完整查询的标题奖励
同样只计入最佳匹配一次。规范化后重复的译文或同时命中多个字段不会额外加分，每个 Action 只返回
一次。结果先按 score 降序，再按 `action_id` 升序排列；禁用 Action 会在排序结果截断到 v0 上限
八项之前被过滤。同一查询及 snapshot 下，切换界面语言不会改变 Action ID、分数或顺序。当前语言
只解析展示标题、可选描述和反馈，Action 缺失当前语言文本时回退英文。

搜索结果是冻结的可序列化数据，只包含身份、已解析展示文本、
可选安全 icon metadata 和 score；icon 与 Action 集合都不影响匹配、评分或排序，结果绝不包含
executor 或 registry 内部状态。

App Shell 将这些结果实现为 combobox/listbox 交互，并使用固定四个视觉列和最多两行。第一项默认
选中；左右键移动到相邻结果，上下键在目标存在时按四项移动。组合草稿保留已提交结果和选择；
组合会话、原生 composing 按键和 IME 229 标记优先于 Escape、Enter 和方向键。在输入法处理之外，
移动不循环，Escape 清空搜索，
pending dispatch 会阻止重复执行。成功会清空查询；类型化 dispatcher failure
会保留查询和选中项，同时显示安全的本地化反馈。结果数量、空状态、pending、成功和失败状态通过
live region 播报，而不会形成第二个可见结果分区。结果网格在现有 surface 内保持有界，不会调整原生
窗口尺寸。

## Launcher Action 集合

Rust 在独立的应用配置文件中持有版本化 `LauncherActionCollections` snapshot。
`recent_action_ids` 是从新到旧的 MRU 列表，`pinned_action_ids` 保持固定顺序。两个集合都只包含唯一、
经过校验的 Action ID，且最多八项。文件缺失时返回空集合；严格读取会拒绝格式错误的版本、字段、ID、
重复和超限数据。写入使用已同步的临时文件再原子替换，并返回不包含路径或文件内容的稳定安全错误。

TypeScript client 只公开读取、记录成功使用和设置固定状态操作。React 通过当前不可变 registry
snapshot 解析已存 ID，保持顺序，隐藏缺失或禁用 Action，但不删除或替换这些 ID。只有成功 dispatch
才记录最近使用；dispatch 失败不记录。最近使用持久化失败不会把已成功 Action 改写为失败。固定与
设置固定状态的 typed client 与 Rust 持久化合同继续保留，但 Launcher Home 当前只读展示已确认的
Pinned Action；每张卡片只提供主 Action，不提供固定、取消固定或菜单入口。已有 ID 不迁移、不重排；
未来管理入口必须通过独立且已接受的变更定义。

插件管理通过可信 Settings surface 交付；当前 Contract 不含 Manifest permission 或 grant 提示。
安全插件 icon 解析仍是独立能力。
scoped resource、生命周期写操作、隔离 Child WebView Runtime 及其私有 Session 已分别交付，但不会改变
Action collection 语义。
生产 Plugin Action 现在只会在其投影目标 Page available 时出现。持久化 Plugin Action ID 可以自然
隐藏和恢复，而不会从最近使用或已固定存储中删除。

## Host 页面与偏好

Host 与 Plugin Page 共用统一的 Host-owned Page Registry，以及扁平的 `owner_id`、`page_id` 与
`opened_by_action_id` `ActivePage` 身份。Registry 保护 `lensx.core`，按插件 provider 原子替换完整
Page 批次，并返回隔离且确定性的 snapshot。私有 route、provider
bookkeeping、安装事实和 Runtime entry 不会进入 `ActivePage` 或展示 props。

`AppNavigationService` 在把 `ActivePage` 交给调用 surface 的 handler 前预检当前 descriptor 与
availability。每个窗口最多拥有一个活动插件实例。打开相同 Page 只复用该 surface 的当前实例；
分离后从 main 打开该 Page 会创建新的独立实例。分离移交现有 navigation 与 activation channel，
不 dispose 或 replay。Registry 失效会关闭全部受影响实例；保持相同 available 身份的 metadata
更新不会关闭它们。插件不会获得 React setter、navigation handler、Registry mutation API、renderer
或 Tauri 对象。

页面上下文 resolver 从 Page resolution 与 Launcher Registry snapshot 派生当前本地化 Owner、Page
标题与 opening Action 名称。缺失 `zh-CN` Owner 文本时回退 `en-US`；opening Action 缺失时回退当前
Page 标题。Host Page 使用受保护 Host icon token；在 scoped resource resolver 交付前，Plugin Page
使用通用 provider icon。显示字符串不会复制进 `ActivePage`，因此 locale 与 metadata 更新会从当前
事实重新解析。

`lensx.core/settings` 渲染可信 Host Page surface。available Plugin Page 在每个窗口渲染一个 Host-owned
slot，同时由 Rust 创建其 native Child WebView sibling。Host 私有 resolver 会交叉检查 Page、
Registration revision、Resource identity、isolated `entry_url`、route、generation、native source
与 attempt。closed bridge 和 Session 只会为该实例进入 ready。close 与 retry 撤销目标实例；已提交的
generation 失效与 replacement 撤销受影响的兄弟实例，App teardown 撤销全部实例。Manifest `0.4.0` 与 Host API `0.4.0`
既不暴露 native Window method，也不暴露 Child WebView identity。

设置在现有 `main` Tauri 窗口中渲染。左侧受控纵向导航包含“偏好”、“插件”和“快捷键”，默认选择“偏好”；
右侧内容区只渲染当前部分。解析后的 `lensx.core/settings` 身份会启用 edge-to-edge App Shell modifier：
主题 token 横边界分隔共享 Header 与 body，纵边界分隔导航与内容，右侧内容在固定 `650×600` Host Page
presentation 内独立滚动。“偏好”控制受支持的 `light`/`dark` 主题与 `en-US`/`zh-CN` locale；“插件”
保留内部 list-detail 管理 surface，通过一个 typed Host 私有 service 覆盖安装、replacement、lifecycle、
卸载和仅 disabled 时的数据清除。
外部作者应使用[插件开发入口](../plugin-development/index.md)，而不是本维护者 overview 中的细节。

Rust 持有完整 `AppPreferences` payload，并在应用配置目录中保存 `preferences.json`。文件缺失时
返回 `light` 和 `en-US`；无效内容与 I/O 失败返回稳定、可序列化且安全的错误。写入先生成临时文件
再替换目标文件。TypeScript 桌面 adapter 会校验成功 payload 和错误 payload。

设置通过串行保存链写入完整偏好 snapshot。只有 Rust 确认写入后，根主题与语言 Provider 才会
切换。写入失败会保留最后确认的 Provider 值并显示本地化反馈；启动读取失败会使用安全默认值并保留
本地化诊断状态。

## 分层模型

```text
┌─────────────────────────────────────────────┐
│ React 展示层                                │
│ 页面、交互状态、视图组合                    │
├─────────────────────────────────────────────┤
│ 应用与领域服务                              │
│ 启动器概念、编排、契约                      │
├─────────────────────────────────────────────┤
│ 类型化桌面适配器                            │
│ 可序列化的 Tauri command 与 event           │
├─────────────────────────────────────────────┤
│ Rust 桌面运行时                             │
│ 原生集成、持久化、特权操作                  │
└─────────────────────────────────────────────┘
```

扩展运行时通过明确的 Host 契约接入。它们不能绕过应用服务直接访问 React 状态、Tauri
内部实现或具有特权的原生 API。

## 职责边界

### React 前端

前端负责：

- 展示与视图组合；
- 临时交互状态；
- 应用界面内的键盘和焦点行为；
- 主题和语言展示；
- 通过类型化应用适配器和桌面适配器发起调用。

只要业务规则能够表示为可测试的领域函数或服务，就应使其独立于 React 组件。

### Rust 桌面运行时

Rust 负责：

- 原生窗口和操作系统集成；
- 特权操作和安全敏感的校验；
- 持久化和文件系统边界；
- scoped plugin resource 授权、安全文件打开与 protocol response；
- macOS WKWebView frame classification，以及 commit 前的 document navigation、new-window 与
  download enforcement；
- 对性能敏感的后台工作；
- 稳定的 Tauri command 和 event。

Rust 不能通过 Tauri 边界泄漏内部实现类型。

### 跨边界契约

前端、Rust 和扩展边界使用的 payload 必须：

- 具有明确类型；
- 可以序列化；
- 在信任边界进行校验；
- 在外部消费者依赖时进行版本化；
- 足够稳定，可以独立测试。

除非已接受的契约另有规定，跨语言序列化字段使用 `snake_case`。

Host 私有 Resource Contract 遵循该边界：可信 TypeScript 只提交 entry ID 与调用方观察到的
Registration revision；Rust 派生当前 plugin identity/version/entry 与 opaque URL；每个 custom-protocol
request 都依据当前 Manager generation 与 Installer-owned payload 重新验证进程内 scope。React
presentation prop 与公共 plugin package 都不会获得 installation path、digest、record key 或通用文件
读取器。macOS Child WebView Runtime 通过 Host 私有 adapter 消费该资源读取基础。已交付的进程内 Session
会认证 source-bound bridge 并比较相关 current facts，不会把无关 Registration revision 变化当成 identity 变化。
Session state 不持久化，也不改变 Registration 的 `inactive` read model；公共 SDK transport、Host API
与完整 CSP 仍是独立工作。

启动时始终在 debug 和 Release 构建中绑定 Resource authority、Ready/RPC dispatcher，以及
dispatcher 的 Tauri state。debug assertion 可以检查初始化返回的标志，但不能包含初始化调用本身，
因为优化构建会省略这些断言。

## 依赖方向

- UI 组件可以依赖应用服务，但不能直接依赖 Rust 内部实现。
- 应用服务可以依赖抽象适配器和领域契约。
- Tauri 适配器负责在应用契约与原生 command 之间转换。
- 原生服务不能依赖前端组件结构。
- 扩展契约不能依赖私有 React 模块。

不要为语言、主题、持久化偏好或已注册能力建立并行事实来源。

## 横切要求

- 英文是应用默认语言，同时支持简体中文。
- 明暗模式使用 Semi Design 支持的主题机制。
- 键盘访问和可见焦点属于一等需求。
- 跨边界错误必须可诊断，并且能够安全展示或记录。
- 规划中的行为必须先经过 OpenSpec，才能成为稳定的能力契约。

## 可配置快捷键

Rust 独立拥有 v3 `shortcuts.json`，不与 `AppPreferences` 或集合混写。`launcher` 是单个组合键/
双击 trigger，不再同时配置两个入口。读取返回已确认配置、
revision、逐绑定运行状态与有界诊断。写入比较预期 revision，使用一份共享规范化/保留策略校验，
暂存文件、预注册新增组合、释放旧注册、提交存储，再发布映射。失败执行补偿并核对实际存储和注册；
恢复能力不确定时进入 degraded 并禁止不可恢复的隐藏。存储结果不确定时，自动目标/布局对账
不得解除降级；必须由明确保存事务重新确认存储。无效启动文件保留且不执行；仅无效或缺失情形
尝试默认恢复键。有效自定义恢复键失败时，绝不将已分配给 Action 的默认组合重新用作唤出。

可空 `detach` chord 是应用内命令，默认 `Cmd+D`，不属于 Action，也不进行全局注册。它与
Launcher 及全部保留 Action 绑定共享 canonical 冲突校验，包括不可用 Action。本地 monitor
不可用单独反馈，不使已确认的 Launcher 恢复入口降级。清除分离键后，需在设置中重新指定组合键才可分离。

不可用 Action 保留配置和内部占用，但释放原生注册；重新出现时重新核验当前目标并尝试 OS 注册。
当 Launcher 使用已注册的组合键、翻译使用双击时，被动监听失效只会暂停翻译绑定。如果双击是唯一的
Launcher 入口，Host 会复核权限，并在允许观察时尝试建立监听。权限已撤销、实际建立失败或观察线程
已停止时，入口需要修复。等待重试或重建成功期间，原本隐藏的窗口保持隐藏。选定组合键注册失败、
Launcher 迁移未解决或补偿结果不确定也需要修复。

受信主 Host 可以申请输入监控权限、打开固定的 macOS 输入监控设置页或静默复查权限。
申请和跳转分别由用户发起，两者都要求主窗口可见且聚焦、存在相关已保存绑定、当前未录制。
调用方不能指定 URL 或应用路径。Host 串行处理这些交互，等待弹窗或打开设置期间不持有
快捷键服务锁。插件和分离窗口外壳均无权调用这些命令。

申请前先检查运行中的进程，即使授权状态未变也会返回新快照。打开设置的回执只能确认
系统接受了请求。静默复查不会修改 macOS 权限。发现授权失效时，Host 会暂停双击执行。
复查也可以报告监听尚未就绪。只有观察线程确认监听已启用后，才能将双击标为生效。
监听中断时，排队中的双击失效，普通组合键独立处理。复查不会保存配置
或执行目标。如果唯一唤出入口失效，仍遵循原有窗口修复规则。

快捷键执行、安全隐藏和自动修复各自判断。系统休眠、显示器休眠和会话切出会暂停输入。安全输入也会
中断监听，包括用户在普通密码框中输入时。中断会撤销旧的候选手势、录制和排队中的快捷键动作，
恢复后需要新手势才能执行。唤醒、会话切回或安全输入结束时，Host 重新检查当前入口。中断后，
自动修复显窗还需要收到普通桌面应用的新激活通知，并核实该应用正处于前台、已知中断已全部解除。即使输入监控
权限已撤销，Host 也能取得这项桌面证据。修复期间保留用户选择的绑定。失焦隐藏检查已发布的修复状态。应用内 `Cmd+W` 隐藏还要求当前 Launcher 快捷键可用。
分离还要求快捷键当前可用且没有活动录制租约。即使服务锁正忙，准入检查也能读取这些状态。

组合键身份保存原生物理键代码。Host 提供当前布局标签（含 Command 专用布局语义）；录制同时检查
当前语义键与物理保留别名。布局变化刷新标签和注册资格，不重写配置。
macOS 主线程读取键盘输入源，将普通和 Command 修饰下的键位转换复制到 Rust 快照。监听线程
使用该快照发布快捷键状态。按键按下时仍在主线程按当前布局校验，布局切换后松键也能释放原组合键。
共享策略拒绝保留编辑/系统组合与内部重复；注册错误不能枚举其它应用的
全部快捷键。被动双击不具有 OS 独占预约。

macOS listen-only adapter 只向纯单调时间状态机提供事件事实，不保存字符或修改输入。双击必须
来自同一物理修饰键，每次按住最多 200 毫秒，两击间隔最多 300 毫秒，再静默确认 300 毫秒。
第三击、其它键/修饰键、鼠标按键与滚轮会取消，移动鼠标不会。权限丢失、安全输入、睡眠/唤醒、
配置与录制转换清除旧候选。只在用户明确操作时请求监听权限。恢复观测先采样当前仍按住的物理键/鼠标键；源事件时间戳与
静默确认共用单调时钟，并在确认前处理排队输入。不支持的修饰键只中断候选，不成为手势。

观察线程通过与确定性后端共用的唯一资源所有者，最多持有一个 session-level、listen-only tap
及其 RunLoop source。当前 RunLoop 为借用引用；所有者只释放创建 tap 和 source 时取得的引用。
tap 创建后立即受管，因此 source 创建失败或 tap 始终未启用时不会残留半初始化注册。只有 source
已附加且 tap 已启用，才能发布 `Active`。清理可重复调用：先用 `CFMachPortInvalidate` 使 tap
失效，再从原 RunLoop 和 mode 移除已附加的 source，释放 source，最后释放 tap。旧资源清理完成
后才开始创建替代监听。回调状态保持存活直至原生清理结束。Host 持有工作区通知订阅，输入观察线程
退出后仍可接收通知，Host 停止时释放订阅。原生资源析构不获取快捷键服务锁。

会话原子快照在通知获取服务锁之前记录各个可重叠的中断原因及其代次。亮屏只解除显示器休眠。
登录界面、会话切出、系统休眠或安全输入仍可阻止监听。tap 回调、监听建立以及排队中的窗口动作
或 Action 派发均核对代次，即使两次轮询之间完整经历睡眠和唤醒，旧输入流也会失效。
已受理且仍待派发的 Action 会收到失败回执，Host 再次就绪时不会重放。

配置、录制、隐藏和手势 epoch 重置期间，只要仍获授权、仍需观察且 tap 健康，就保留同一 tap。
tap 禁用、回调中断或观察间隔异常则先撤销 admission、清除候选，再清理资源。权限丢失、Secure
Input、睡眠或不再需要观察也会终止当前资源，在重新允许且需要观察前禁止创建。首次符合条件
即可尝试创建；后续尝试使用单调时间，至少相隔一秒，不累积重试队列。恢复时先采样当前物理状态，
再恢复 `Active`；已退休回调和旧候选不能执行恢复后的手势。停止、服务锁中毒和观察线程异常
退出会撤销 admission 并释放资源；已停止的观察器不能重建。既有唯一双击策略继续保留修复和
退出入口、禁止不可恢复的隐藏，不新增 fallback 组合键。共享服务健康且仅被动监听故障时，普通
组合键保持独立；共享服务损坏时保守降级。

即使原生 run loop 没有输入源或提前返回，观察线程也会在快捷键状态锁外完成 10 毫秒等待，
避免空闲或未授权的监听持续查询主窗口。排队输入仍先于纯时间手势确认处理；普通组合键注册
仍独立于被动监听授权。

录制由最长 30 秒的原生 lease 持有，可见且正在录制的设置页面负责续期。保留原生注册但暂停目标
执行；即便 WebView 收不到已注册组合，原生事件仍能提供候选。失焦、隐藏、Host 失效、到期、取消
和退出撤销 lease，并在当前按键松开后才接受新输入。裸 Escape 取消，带修饰键的 Escape 仍是候选；
前台 Cmd+W/Q 保留原生语义。

Host 每次调用携带不可变的 normal/shortcut 来源。只有认领当前原生绑定才产生 shortcut；UI 与
插件 `actions.open` 都使用 normal。等待准入最多 32 项、10 秒截止，失败明确反馈。已接纳调用的结果保留在准入容量内直到 Host
可接收；反馈不可用不会静默释放容量并接受无限调用。ActivePage
仍只有 owner、Page 与 opening Action 身份。同页调用复用 Runtime 与输入，activation 独立进入
当前 attempt。每次成功 dispatch 只更新一次 Recent，不受可选插件回调业务结果影响。

### 快捷键配置迁移与行式编辑

Host 将有效 v1/v2 文件读取为 v3 投影，不重写原字节或 revision；下次明确保存成功后提交 v3。有效 v1
双入口保留原始文件，并通过 `launcher_migration` 暴露两个旧候选；投影中的组合键占位不生效。
在用户选择一种类型并明确保存解决迁移前，窗口保持可见，其它配置写入被拒绝。不确定提交先重读，
再判断能否清除迁移事实或确认持久化。

既有全局 Launcher 或 Action 占用 canonical `Cmd+D` 时，迁移保留原绑定并把分离键投影为关闭。
版本化的 Host-owned `detach_migration` 记录跨无关保存与重启保留待决选择，即使原冲突目标后来
改变也不静默清除。只有已确认的分离改键、清除/保持关闭选择或分离专用默认恢复才解决该记录。
仅恢复 Launcher 默认值不会改变分离键或其待决选择；恢复分离默认值仍需拒绝当前冲突。

设置显示一条唤出行（标题、类型、键位）、固定的应用内分离 chord 行和多条 Action 行（类型、键位、Action、删除），列表下方
提供新增。草稿和行内编辑在完整且明确保存前只存在于本地。Action 改绑在同一候选中删除旧 ID 并
加入新 ID，不覆盖已有绑定。原生 revision/事务校验仍是权威；成功删除后在列表内恢复焦点。
