# my-media-sub 持续开发路线与进度台账

> 本文件是项目后续工作的**唯一持久化计划入口**。每完成一个任务，必须同步更新复选框、证据和“当前执行指针”，以便跨会话、跨上下文继续。
>
> 最近更新：2026-12-26

## 状态说明

- `[x]`：已完成，并有代码/测试/文档证据。
- `[-]`：进行中，尚未满足全部验收条件。
- `[ ]`：待开始。
- `[!]`：需要产品决策、外部条件或明确授权。

## 当前执行指针

- **当前阶段**：v2.8.6 已发布并完成 NAS 上线验证
- **当前任务**：发布提交的 CI、Linux 下载包、main 与版本镜像及 NAS 部署均已核验完成
- **下一任务（建议）**：在真实部署中核对长列表搜索订阅弹窗、自动追更与安全策略表现
- **后续阶段**：保持单实例安全模型与 JSON 单写；未经明确需求不启动多用户、SQLite 或第二 Provider
- **当前发布基线**：v2.8.6（[正式 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.6)；tag 指向 `13a9c7bdbcb7343f9c5b8afabfec0ec43bdfcfab`，数据和 API 契约不变；[升级指南](upgrade-v2.8.6.md)）
- **工作树状态**：工作分支为 `main`；以 `git status --short --branch` 为准，历史阶段交接记录保留在下方作审计

> **本轮评审的完整清单与后续待办见
> [docs/code-review-2026-09-21.md](code-review-2026-09-21.md)。**
> 该文档逐条说明了哪些条目已修复、哪些仍待处理，是 `P23+` 的实际计划入口。
> 「当前发布基线」已纳入 CI 门禁，见 `scripts/check-doc-drift.py`。

历史评审留档：[2026-07-26 代码评审](code-review-2026-07-26.md) 与 [前端评审](frontend-design-review-2026-07-26.md)。其中旧问题以本台账后续修复记录为准。

---

## v2.8.6 发布与产物核验（2026-12-26）

- [x] 完成 PR #21 合并：彻底修复搜索预览/订阅弹窗随结果列表偏移的问题并统一弹窗栈，加固认证限流、Host 校验、SSRF DNS 钉死、自更新安全、跨平台编译、连接池复用、日志脱敏与异步阻塞 I/O。详见 [CHANGELOG](../CHANGELOG.md) 和[升级指南](upgrade-v2.8.6.md)。
- [x] 应用、OpenAPI、静态资源与发布文档对齐至 `2.8.6`，PWA 缓存代次为 `v2.8.6-modal-fix-1`。备份格式、API 契约和 Store schema 不变。
- [x] 定点升级 `serde_json 1.0.157` 修复 `RUSTSEC-2026-0649` / `0650` / `0659`，并刷新已撤回的 `serde` / `pin-project-lite` / `ecdsa`，依赖审计零例外通过。
- [x] [main CI](https://github.com/hellomrli/my-media-sub/actions/runs/51934185357) 的 Rust、MSRV 和 Docker 构建 / 启动测试全部通过；[主线镜像](https://github.com/hellomrli/my-media-sub/actions/runs/51935676900)、[Release](https://github.com/hellomrli/my-media-sub/actions/runs/51935710149) 与[版本镜像](https://github.com/hellomrli/my-media-sub/actions/runs/51935710264) 全部成功。
- [x] GitHub Release `v2.8.6` 为正式非草稿 / 非预发布版本；Linux x86_64 归档 `my-media-sub-v2.8.6-linux-x86_64.tar.gz` 为 9,539,614 字节，资产 SHA-256 `0340e6f4910d343188e57c7e34f34fbc25ecaf4a30b7fad5adec1713a1698580`（本次无 `.minisig`）。
- [x] GHCR `ghcr.io/hellomrli/my-media-sub:latest`（与 `2.8.6` / `v2.8.6` / `2.8`）摘要 `sha256:008437ecb60701af37eee16adbe77d9e37ede17e81060219de0c2fc8b474f69b`，镜像标签版本 `2.8.6`、源码提交 `13a9c7bdbcb7343f9c5b8afabfec0ec43bdfcfab`；NAS 容器已备份并更新为 `healthy`。

---

## v2.8.5 发布与产物核验（2026-11-27）

- [x] 六项修复和回归已就位：备份轮换、旧归档实例锁、实际转存画质、维护后补转、Aria2 跨目录同名与 PWA 离线首页。详见 [CHANGELOG](../CHANGELOG.md) 和[升级指南](upgrade-v2.8.5.md)。
- [x] 应用、OpenAPI、静态资源与发布文档对齐至 `2.8.5`，PWA 缓存代次为 `v2.8.5-shell-1`。备份格式和 Store schema 不变。
- [x] 定点升级 `url 2.5.9` 及其依赖 `form_urlencoded 1.2.3`，修复 `RUSTSEC-2026-0592`。本地依赖审计四项均通过，无例外；Rust 1.89 MSRV、Clippy、753 项 Rust 测试（另 2 项按设计忽略）、209 项前端测试和静态检查通过。
- [x] [main CI](https://github.com/hellomrli/my-media-sub/actions/runs/45868394189) 的 Rust、MSRV 和 Docker 构建 / 启动测试通过。[主线镜像](https://github.com/hellomrli/my-media-sub/actions/runs/45869416683/attempts/2) 首次运行被并发工作流取消，重跑同一提交后构建与卷升级测试通过，再推送 annotated tag。
- [x] [Release](https://github.com/hellomrli/my-media-sub/actions/runs/45871049410) 和[版本镜像](https://github.com/hellomrli/my-media-sub/actions/runs/45871049389) 成功。GitHub latest 非草稿、非预发布；发布说明及文档链接与 tag 一致。Linux x86_64 归档为 9,473,525 字节，实测 SHA-256 `0924ab0507c2bd2d7cec13d525fefb750d1b7e8b44809ae5fb7ccf58dfd2e1e2`，与校验文件及 GitHub 资产摘要一致；本次无 `.minisig`。
- [x] 随包 109 个静态与文档文件逐一匹配 tag；发布二进制报告 `2.8.5`，使用随包资源通过启动、Docker 入口及从真实 v1.3.0、v2.8.4 发布二进制升级的测试。
- [x] GHCR 的 `2.8.5`、`v2.8.5`、`2.8`、`latest`、`sha-ef25ac4` 指向 `sha256:a8cd0d78785f4a6becac22062a335aa0fbaaeff0c1516ee333d9623351c137ef`。Linux amd64 配置中的版本和源码提交均已核对，`main` 镜像也是同一源码提交。

---

## v2.8.4 发布与产物核验（2026-11-21）

- [x] 已获推送 GitHub、编译并发布新版本的明确授权；选择未使用的 v2.8.4，包含后台调度与日期依赖维护和未单独发布的 v2.8.3 手机日历修复。
- [x] 同步 Cargo / OpenAPI / HTML 资源 URL / Service Worker 至 `2.8.4`，PWA 缓存代次为 `v2.8.4-scheduler-1`；补齐 README、CHANGELOG、升级指南、部署与文档索引。
- [x] v2.8.4 本地 745 项 Rust / 208 项前端测试通过，另 2 项外网 Rust 测试按设计忽略；格式、Clippy、Rust 1.89 MSRV、零例外依赖审计、ESLint、HTML/CSS/OpenAPI/文档与工具链门禁通过。
- [x] Rust 1.99.1 正式构建版本为 `2.8.4`；二进制与 Docker 入口 smoke、10 秒稳定性检查（1,804 次请求、3 份保留备份）通过。真实 v1.3.0 / v2.8.2 旧发布包先校验同名 SHA-256，再用临时数据完成二进制升级 smoke。
- [x] 正式二进制真实浏览器回归通过，覆盖手机周日历、PWA、搜索、电影保存与剧集画质、换源、跳季详情、六种流水线状态与四类下载任务，检查 1440px / 390px 布局；浅深色主题各测 136 个文字与控件，最低对比度分别为 4.68:1 / 4.75:1。
- [x] 发布提交 `046402e005766126738f56b98ba01162a438d47c` 已推送 main；[CI](https://github.com/hellomrli/my-media-sub/actions/runs/44866272768) 的 Rust、MSRV 与真实 Docker build / smoke 全部成功，两个依赖审计步骤均通过。云端 lib 行覆盖率为 65.06%；正式二进制浏览器检查与真实 v1.3.0 数据升级通过，浅深色主题最低对比度 4.69:1 / 4.75:1。
- [x] [main Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/44867419073) 发布并通过真实数据 / runtime 卷升级 smoke 后，推送指向同一已验证提交的 `v2.8.4` annotated tag；[Release](https://github.com/hellomrli/my-media-sub/actions/runs/44868103983) 与 [版本 Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/44868103987) 全部成功，版本镜像的真实 v1.3.0 卷升级验证通过。
- [x] [v2.8.4 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.4) 为 latest 正式版，非 draft / prerelease；实际下载的 `my-media-sub-v2.8.4-linux-x86_64.tar.gz` 为 9,462,567 bytes，同名校验文件与 GitHub 资产摘要一致，SHA-256 为 `d6e022cb5e0afb3f0009a22832d6b8c85169cd60b69d0101078d75737bdc94be`。
- [x] 随包静态资源、文档及 README / CHANGELOG 共 108 个文件，逐一匹配发布 tag；发布说明与版本 README 提取结果一致，文档链接指向 `v2.8.4`。实际云端二进制确认版本 `2.8.4`，使用随包静态资源通过启动、Docker 入口以及真实 v1.3.0 / v2.8.2 旧发布二进制的数据升级 smoke。
- [x] GHCR 的 `2.8.4`、`v2.8.4`、`2.8` 与 `latest` 指向同一镜像，Linux amd64 配置的版本与源码提交分别为 `2.8.4`、`046402e005766126738f56b98ba01162a438d47c`；镜像摘要为 `sha256:f8c16525ec99d404522ce73bac3e801e3b3418f1507efbe5342f9392503609ff`。另已核对 main 镜像的源码提交相同。
- [!] 真实账号的夸克签到 / 分享、Aria2 下载、TMDB 查询与 Web Push 送达仍待部署验证；自动回归使用临时数据和本地夹具，本轮未修改真实业务数据或配置。
- 签名状态：本次发布工作流未配置 `MINISIGN_SECRET_KEY`，实际 Release 没有 `.minisig`；已设置 `SELF_UPDATE_PUBLIC_KEY` 的在线更新客户端会拒绝无签名归档，可使用 Docker Compose 或独立二进制升级。
- 部署、测试与回滚步骤见 [v2.8.4 升级指南](upgrade-v2.8.4.md)，完整门禁见 [发布流程](release-workflow.md)。

---

## 后台调度与日期依赖维护（2026-11-21，纳入 v2.8.4）

- [x] 承接工作区中的定时器草稿，完成固定间隔与北京时间整点调度：休眠 / 暂停 / 时钟前跳后只补跑一次，后续周期继续；回拨不推迟固定间隔，同一天的每日执行不重复。19 项可控时钟回归全部通过。证据：`src/services/timer.rs`。
- [x] 配置读取、旧循环停止与新循环安装共用生命周期锁；新增在等待锁期间关闭配置的两条确定性回归，以及实际 `POST /api/settings` 反复启停、修改间隔和签到时间的 API 回归。订阅与签到重载继续共享执行守卫，自动签到先核对当天成功记录。证据：`src/services/subscription_scheduler.rs`、`src/services/quark_signin.rs`、`tests/api_integration.rs`。
- [x] 日期处理迁至 `jiff 1.0.1`，覆盖日历 / Telegram、通知静默时段、星期规则、文件上传时间排序、资源新鲜度与更新进度时间；保持 UTC 显式偏移与毫秒 / 微秒 / 纳秒的既有序列化格式。证据：`src/utils/time.rs`、`src/services/media_calendar.rs`、`src/services/source_quality.rs`、`src/services/episode_tests.rs`。
- [x] 锁定包数 259 → 238，完整移除 `chrono` / `chrono-tz` / `tokio-cron-scheduler`；刷新公告后的 `cargo deny --locked check` 四项通过，`ignore = []` 不变。两条停止维护公告为 `RUSTSEC-2026-0543` / `RUSTSEC-2026-0555`；既有重复版本与未使用许可证许可项仍按原策略告警。证据：`Cargo.toml`、`Cargo.lock`、[安全审计记录](security-audit.md)。
- [x] 745 项 Rust 测试与 208 项前端测试通过，另 2 项外网 Rust 测试按设计忽略；格式、Clippy、Rust 1.89 MSRV、HTML/CSS/OpenAPI/工具链与文档检查通过。Rust 1.99.1 正式构建和二进制 / Docker 入口脚本 smoke 通过，10 秒稳定性检查完成 1,856 次请求、保留 3 份备份。
- [x] 真实进程暂停恢复核验：直接编译当前 `timer.rs` 的独立临时探针，1 秒间隔运行，首次触发后 `SIGSTOP` 暂停 3.5 秒再恢复；8 秒内共触发 5 次，补跑后继续周期执行。正式二进制分别在 `TZ=UTC` / `Asia/Shanghai` / `UTC-8` / `America/New_York` 启动，时区诊断偏移正确，日历均保持北京时间，更新进度均输出原有 UTC RFC 3339 格式；全部使用临时数据目录。
- [x] 正式二进制的 390px / 1440px Chrome 回归通过，覆盖日历、搜索、电影保存、画质选择、换源、跳季详情与下载状态；浅深色主题各测 136 个状态文字与控件，最低对比度 4.68:1 / 4.75:1。证据：`scripts/smoke-browser.sh`、`scripts/smoke-search-browser.mjs`。
- [x] 只读核对发布准备前的云端状态：main 提交 `20eb770899d11c8efb345e880ae16900f8c9bdf6` 的 [CI](https://github.com/hellomrli/my-media-sub/actions/runs/44286163763) 因上述两条停止维护公告在依赖审计步骤失败，MSRV 与 Docker build / smoke 成功；当时 GitHub 最新正式版为 v2.8.2，`v2.8.3` tag 与 Release 查询均为 404。后端与日历改动统一纳入 v2.8.4，发布说明已覆盖完整范围。
- [!] 真实夸克签到 / 分享、Aria2 下载、TMDB 与 Web Push 的端到端验证仍需实际部署配置；当前回归使用本地夹具。真实镜像构建与发布产物核验记录在上方 v2.8.4 发布阶段。

---

## v2.8.3 日历样式合并与手机周视图修复（2026-11-17 至 2026-11-18）

- [x] `tailwind/input.css` 中分散在十余处的日历规则合并为「更新日历」一节，2766 行减到 2533 行；删除六个模板已不使用的类和 `is-compact` 标记。证据：`tailwind/input.css`、`static/partials/page-dashboard.html`。
- [x] 真实 Chrome 计算样式比较：31 个场景、每场景 2008 个元素（含伪元素、普通与悬停），约 18.7 万个快照；641px 及以上尺寸与位置完全一致，其余差异不改变渲染结果。范围与局限见 [前端评审](frontend-design-review-2026-11-12.md)。
- [x] 修复手机周视图条目比可用宽度更宽、剧名被卡片边缘裁掉，以及视图右缘伸出卡片 11px 的问题（v2.8.2 已存在）；浏览器回归新增检查，换回旧样式后按预期失败。证据：`scripts/smoke-search-browser.mjs`。
- [x] 208 项前端测试、Rust 测试、ESLint、HTML/CSS 生成一致性、类名覆盖、文档漂移检查与 debug 二进制的真实浏览器回归通过；样式表修订号与 PWA 缓存代次改为 `calendar-styles-1` / `v2.8.3-calendar-styles-1`。
- 保持 v2.8.2 发布基线，不改 API 和 JSON Store schema；未做正式构建、MSRV、依赖审计和升级 smoke，这些留到发版门禁。

---

## v2.8.2 发布与产物核验（2026-11-15）

- [x] 保留并提交两轮界面修复，合入 main 的文档整理；版本面同步至 `2.8.2`，新增升级指南和历史摘要。
- [x] 增加实际页面 API 加载的浏览器夹具：多季剧集筛选、六种流水线状态、四类下载任务、订阅详情跳转及 1440px / 390px 布局。
- [x] 新回归发现补集按钮辅助文字只有 2.93:1 对比度；移除该透明度及流水线编号的淡化动画，未启用步骤改为虚线边框。
- [x] 修复原始状态响应导致跳季标签显示成连续区间的问题，回归用例确认修复前失败、修复后通过；下载分类标签在切页、分类切换和缩放后滚入可见区域。
- [x] 操作按钮回归发现 Alpine 将空字符串绑定为 `disabled`，修复五类下载任务按钮的布尔绑定；新增空闲可用与按任务锁定的浏览器检查。
- [x] 本地 719 项 Rust / 208 项前端测试通过，另 2 项外网 Rust 测试按设计忽略；格式、Clippy、Rust 1.89 MSRV、依赖审计、ESLint、HTML/CSS/OpenAPI/文档与工具链门禁通过。
- [x] Rust 1.99.1 正式二进制版本 `2.8.2`；二进制与 Docker 入口 smoke、10 秒稳定性检查（1670 次请求、3 份保留备份）、真实 v1.3.0 / v2.8.1 发布二进制升级 smoke 通过。旧归档先验证同名 SHA-256。
- [x] 正式二进制真实浏览器回归通过，浅深色主题各测 136 个元素，最低 4.68:1 / 4.75:1；覆盖跳季标签、六种流水线状态、下载分类与操作按钮、1440px / 390px 布局。README 测试数据截图同步，CSS 由 Tailwind 3.4.17 生成。
- [x] 发布提交 `45dac60b98cdc857c14691abe782f89b4f182f3e` 已推送 main；[CI](https://github.com/hellomrli/my-media-sub/actions/runs/43676127658) 的 Rust、MSRV 与真实 Docker build / upgrade smoke 全部成功后推送 `v2.8.2` annotated tag，tag 指向同一提交。
- [x] [Release](https://github.com/hellomrli/my-media-sub/actions/runs/43677073446)、[版本 Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/43677073430) 与 [main Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/43676951425) 全部成功；版本镜像的真实数据 / runtime 卷升级 smoke 通过。
- [x] [v2.8.2 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.2) 为 latest 正式版，非 draft / prerelease；实际下载的 `my-media-sub-v2.8.2-linux-x86_64.tar.gz` 为 9,568,861 bytes，同名校验文件与 GitHub 资产摘要一致，SHA-256 为 `eb924a13465bc8a1e8f5473f7e7b3129ff258dc0bfada3710ddc7f146b36193e`。
- [x] 随包 106 个静态资源、文档与 README / CHANGELOG 文件逐一匹配发布 tag；发布说明与版本 README 提取结果一致，文档链接指向 `v2.8.2`。
- [x] 云端正式二进制确认版本 `2.8.2`、编译器 Rust 1.99.1；使用随包静态资源通过二进制 smoke、Docker 入口脚本 smoke，以及真实 v1.3.0 / v2.8.1 旧发布二进制的数据升级 smoke。
- [x] GHCR 的 `2.8.2`、`v2.8.2`、`2.8` 与 `latest` 指向同一镜像，Linux amd64 配置的版本与源码提交分别为 `2.8.2`、`45dac60b98cdc857c14691abe782f89b4f182f3e`；镜像摘要为 `sha256:947cc345eb9f71265aab1b57395b9f5e5e46b4ec21e9233bd515c46e1f84369d`。另已核对 main 镜像的源码提交相同。
- [!] 真实夸克分享 / Aria2 联调与 TMDB / Web Push 外网验证仍需实际部署账号；自动测试使用夹具，不替代这些实网核验。本轮未修改真实业务数据或配置。
- 签名状态：发布工作流未配置 `MINISIGN_SECRET_KEY`，本次没有 `.minisig`；SHA-256 校验不等同于发布方签名，配置了 `SELF_UPDATE_PUBLIC_KEY` 的在线更新客户端会拒绝无签名归档。
- 发布顺序与产物核验见 [发布流程](release-workflow.md)，部署步骤见 [v2.8.2 升级指南](upgrade-v2.8.2.md)。

## 界面可用性复核（2026-11-12 至 2026-11-15，纳入 v2.8.2）

- [x] 工作台刷新同步更新日历；证据：`static/js/core/shell.js`、`tests/frontend_app_modules.test.js`。
- [x] 统一弹窗显示后的自动聚焦与 Tab 循环，修正新建文件夹的条件；手机当前导航随切页、历史返回和缩放保持可见。证据：`static/partials/`、`static/js/core/router.js`、`scripts/smoke-search-browser.mjs`。
- [x] 分离状态文字和装饰色，改善浅色徽标与订阅辅助文字；重建 HTML/CSS，同步 HTTP 和 PWA 缓存版本。
- [x] 手机订阅工具区收进“更多”，设置概览在手机上默认收起；工作台异常按类别计数并直达对应筛选；“服务在线”取自真实请求结果。证据：`static/js/features/dashboard.js`、`static/js/core/shell.js`、`static/js/core/api.js`、`tests/frontend_dashboard.test.js`、`tests/frontend_app_modules.test.js`。
- [x] 工作台布局编辑至少保留一张卡片，移除无效的排序按钮。
- [x] 合并 `.btn-primary` / `.btn-secondary` / `.app-content` / `.settings-pane` 的重复定义，合并前后逐元素比较计算样式；强调色文字改用文字色令牌，修正海报徽标与设置概览可选项的对比度；补上无 `px-*` 按钮缺失的内边距（诊断页、设置保存条等）。证据：`tailwind/input.css`、`scripts/smoke-search-browser.mjs` 的像素级对比度与按钮内边距检查。
- [x] 207 项前端测试、ESLint、HTML/CSS 生成一致性与真实浏览器回归通过。细节和未覆盖范围见 [前端评审](frontend-design-review-2026-11-12.md)。

---

## v2.8.1 前端界面活力化视觉重构（2026-11-04 至 2026-11-05）

- [x] 暖米白浅色主题与午夜影院深色主题重构，引入翡翠绿、珊瑚橙、电光蓝、极光紫与琥珀黄多维色板及极光环境背景；证据：`tailwind/input.css`、`static/styles.css`、`static/manifest.webmanifest`。
- [x] 桌面侧边栏与移动端标签栏多彩模块导航（`data-tab`）、四色侧边高光统计卡、渐变指挥台与悬停响应的 `1080P` / `4K` 票根、三色渐变进度条与立体海报墙悬停反馈；证据：`static/partials/nav.html`、`static/partials/shell-head.html`、`static/index.html`。
- [x] 发布前复核修复手机模块配色未生效、浅色按钮白字对比度不足、海报入场动画覆盖悬停抬升和减少动态效果仍有错峰延迟的问题；新增浅深色主按钮普通/悬停、桌面/手机导航、海报悬停及减少动态效果浏览器断言。证据：`tailwind/input.css`、`scripts/smoke-search-browser.mjs`。
- [x] 同步 `2.8.1` 版本面（`Cargo.toml`、`Cargo.lock`、`static/openapi.json`、`static/service-worker.js`、`README.md`、`CHANGELOG.md`、`docs/upgrade-v2.8.1.md`）；719 项 Rust / 195 项前端测试通过，另 2 项外网 Rust 测试忽略，格式、Clippy、Rust 1.89 MSRV、依赖审计、CSS、OpenAPI、文档及真实浏览器回归通过。
- [x] Rust 1.99.1 正式构建、二进制与 Docker 入口脚本 smoke、10 秒 soak、1440px / 390px 浅深色浏览器回归通过；下载并核对云端 v1.3.0 / v2.8.0 归档 SHA-256 后完成升级 smoke。README 两张测试数据截图同步至本版界面，CSS 使用 Tailwind 3.4.17 逐字节复现。
- [x] 发布提交 `89d7d5f` 已推送 main，[CI](https://github.com/hellomrli/my-media-sub/actions/runs/41867150955) 的 Rust、MSRV 与真实 Docker build / upgrade smoke 全部成功后推送 `v2.8.1` tag，tag 指向同一提交。
- [x] [Release](https://github.com/hellomrli/my-media-sub/actions/runs/41868935258)、[版本 Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/41868934945) 与 [main Docker Image](https://github.com/hellomrli/my-media-sub/actions/runs/41868675232) 全部成功；版本镜像的真实数据 / runtime 卷升级 smoke 通过。
- [x] 下载实际发布的 `my-media-sub-v2.8.1-linux-x86_64.tar.gz`，核对同名校验文件与 GitHub 资产摘要，SHA-256 为 `10267e7aa539dbdbc3375e199ff721b882d1956f3d12932e622f19e1624d9f76`；随包 100 个静态资源、文档与 README / CHANGELOG 文件逐一匹配发布提交，发布说明链接也与预期一致。
- [x] 云端正式二进制确认版本 `2.8.1`、编译器 Rust 1.99.1；使用随包静态资源通过二进制 smoke、Docker 入口脚本 smoke，以及真实 v1.3.0 / v2.8.0 旧发布二进制的数据升级 smoke。
- [x] GHCR 的 `2.8.1` 与 `v2.8.1` 镜像别名一致，Linux amd64 配置的版本与源码提交分别为 `2.8.1`、`89d7d5f21690f50e7065742ee3bc89fc64f73289`；镜像摘要为 `sha256:16d92f7019d2efec2297cc6a845c59d0cc1ab6e4170363242cfac1a9287fd7fe`。
- [!] 真实夸克分享 / Aria2 联调与 TMDB / Web Push 外网验证仍需实际部署账号；自动测试使用夹具，不替代这些实网核验。本轮未修改真实业务数据或配置。
- 签名状态：发布工作流未配置 `MINISIGN_SECRET_KEY`，本次没有 `.minisig`；SHA-256 校验不等同于发布方签名，配置了 `SELF_UPDATE_PUBLIC_KEY` 的在线更新客户端会拒绝无签名归档。
- 发布顺序与产物核验见 [发布流程](release-workflow.md)；以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 与 [v2.8.1 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.1) 的实际结果为准。

---

## v2.8.0 界面、电影保存与画质选择（2026-11-04）

- [x] 青绿 / 杏橙视觉、浅色默认与海报墙、自托管字体、深色偏好兼容及手机弹窗布局；证据：`tailwind/input.css`、`static/partials/`、`static/js/theme-init.js`、`static/fonts/`。
- [x] 电影一次保存与可选 Aria2 下载，精确选择正片文件，执行时重新核对选择；保存证据持久化后解析自己网盘的文件 ID 再下载，避免失败重试导致重复保存。证据：`src/services/media_save.rs`、`src/jobs/worker/media_save.rs`、`tests/media_save_api.rs`。
- [x] 文件名与目录画质探测，固定画质贯穿剧集检查、转存、重命名、详情、日历和换源；旧订阅自动模式兼容，旧电影停止周期追更且保留手动操作。证据：`src/services/media_selection.rs`、`src/services/transfer_rule.rs`、`src/services/subscription_source_switch.rs`。
- [x] 电影 / 剧集表单与换源的画质选择、迟到响应和重复提交保护，OpenAPI 与使用文档同步。证据：`tests/frontend_media_save.test.js`、`tests/frontend_source_switch.test.js`、`scripts/smoke-search-browser.mjs`、[电影保存与画质选择](media-save-quality.md)。
- [x] 719 项 Rust / 195 项前端测试通过，另 2 项外网 Rust 测试忽略；格式、Clippy、Rust 1.89 MSRV、ESLint、HTML/CSS/OpenAPI/文档/工具链检查和 `cargo deny --locked check` 全部通过，不增加审计例外。证据：[本地发布门禁](release-workflow.md#本地发布门禁)。
- [x] Rust 1.99.1 正式构建、二进制与 Docker 入口脚本 smoke、10 秒 soak、390px / 1440px 普通浏览器及电影 / 剧集 / 换源回归通过；校验云端 v1.3.0 / v2.7.7 归档后完成数据升级 smoke。海报墙测试数据截图为 `docs/assets/media-library.png`，可用 `--media-screenshots` 重建。
- [!] 自动测试使用 Provider / 下载器夹具；真实夸克多画质分享与 Aria2 端到端验证需部署账号。本机无 Docker，真实镜像构建与容器升级验证由云端 CI / Docker Image 工作流完成。
- 发布顺序与产物核验见 [发布流程](release-workflow.md)；以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 与 [v2.8.0 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.0) 的实际结果为准。

---

## v2.7.7 安全更新与发布（2026-11-04）

- [x] 核实官方最新稳定版仍为 Rust 1.99.1；保留 1.89 MSRV 并在 README / 开发 / 安全文档中明确两者区别。
- [x] reqwest 升至 0.13.5，统一客户端构建，保留 ring 与 Mozilla 信任根、超时和更新下载白名单；初始化失败关闭、隐式重试关闭。新增 6 项本地 TLS / HTTP 回归，HTTP pool 的 9 项测试全部通过。
- [x] Alpine 升至 3.17.5，官方包 SHA-512 校验通过，保留许可证与来源。npm 官方对实际捆绑的 Alpine / Vue 版本返回空公告；RustSec 刷新后 `cargo deny --locked check` 四项通过，零公告例外。
- [x] 兼容范围内 dry-run 无待更新项；`matchit 0.8.4` 受 axum 精确约束保留，不绕过上游路由约束。迁移后锁文件 259 个包，不含 quinn 链。
- [x] Docker 构建拉取新基础镜像、不缓存运行层并更新系统软件包；Release 加入依赖审计，适配精简 README 的版本提取与链接。同步 2.7.7 的应用、OpenAPI、静态资源、升级文档和下载示例。
- [x] 最终 773 项 Rust / 181 项前端测试通过，另 2 项 Rust 网络测试忽略；Clippy、MSRV 1.89、格式、ESLint、HTML/CSS/OpenAPI/文档/工具链门禁通过，README lint 为 0 错误 / 0 警告。
- [x] 正式构建与二进制、Docker 入口、10 秒 soak、390px / 1440px 浏览器和搜索/剧名回退 smoke 通过；用真实云端旧包验证 v1.3.0 与 v2.7.6 数据升级，校验和均已核对。正式二进制只读 GitHub HTTPS 更新检查通过，编译器标记确认为 Rust 1.99.1。
- 发布顺序与核验步骤见 [发布流程](release-workflow.md)；云端以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 和 [v2.7.7 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.7.7) 为准，不能用本地编译替代云端镜像结果。

---

## 剧名匹配与 README（2026-11-04，开发阶段记录）

- [x] TMDB 空结果后调整剧名，最多 6 次、标题查询共用 30 秒预算，命中或上游错误立即停止；API 与后台刮削共用服务。证据：`src/services/title_normalize/search_queries.rs`、`src/services/metadata/title_search.rs`、`src/api/metadata.rs`、`src/jobs/worker/metadata_scrape.rs`。
- [x] 展示实际尝试的标题，保留年份与手工季度；失败不应用试探词，迟到响应不覆盖新输入或已选元数据。同步 HTML 与 PWA 缓存修订。证据：`static/js/stores/subscriptions.js`、`tests/frontend_subscriptions.test.js`。
- [x] 参考用户提供的 `readme-author` 重写 README，将详细使用、开发与版本内容迁入 `docs/usage.md`、`docs/development.md`、`docs/version-history.md`，补充 `docs/title-matching.md` 与 API 契约。不安装全局 skill，不修改真实业务数据。
- [x] 767 项 Rust 测试通过、2 项网络测试按设计忽略，181 项前端测试通过；Clippy、Rust 1.89.0 MSRV、格式、ESLint、HTML/CSS/OpenAPI/文档/工具链门禁通过。证据：`cargo test --all --locked`、`node --test tests/frontend_*.test.js`、`cargo clippy --all-targets --all-features --locked -- -D warnings`。
- [x] 正式构建与二进制 smoke 通过；Chrome 1440px / 390px 覆盖资源搜索和剧名回退成功/空结果，确认无脚本异常或横向溢出。证据：`scripts/smoke-release.sh`、`scripts/smoke-search-browser.mjs`；真实 WebUI 的测试数据截图为 `docs/assets/metadata-match.png`，可用 `--metadata-screenshot` 重建。
- [x] 参考 skill 的 `readme_lint.py README.md` 返回 0 错误、0 警告；本轮文档的本地文件链接与 Markdown 锚点均可解析。详细内容迁移后仍可从 README 到达，文档明确区分发布基线与未发布增强。
- [!] 本地元数据页面使用 fixture，未用真实 Key 调用 TMDB；本机无 Docker，Compose 启动步骤已静态核对，但真实镜像构建/启动仍待 CI 或部署环境验证。
- 该阶段沿用 v2.7.6 基线，未创建提交、tag 或 Release；后续获得用户发布授权，成果纳入 v2.7.7，见本页当前记录。

---

## 兼容依赖维护（2026-11-04，reqwest 迁移前记录）

- [x] 承接已合入的搜索图片候选回退、过期请求取消与状态隔离、390px / 1440px 搜索浏览器 smoke，以及 Rust 1.99.1 工具链与合并前 Docker 验证；证据：`7b5d321`、`199bf89`。
- [x] 按现有依赖约束与 Rust 1.89 下限更新 52 个锁定依赖，新增 1 个传递依赖 `utf_types`；不改直接依赖版本范围、API 或 JSON Store schema。证据：`Cargo.lock`、`cargo update --config 'resolver.incompatible-rust-versions="fallback"'`。
- [x] 刷新公告并通过 `cargo deny --locked check`：advisories / bans / licenses / sources 全部通过；`deny.toml` 不增加例外。压缩链的 Brotli 9 由上游适配，Web Push 仍使用 `p256` / `ring`，不引入第二套 TLS 实现。
- [x] 补齐 Brotli / gzip / identity 与质量权重协商、大于压缩阈值的 Range 响应、SSE 不压缩回归；证据：`tests/api_integration.rs`。
- [x] 753 项 Rust 测试通过、2 项网络测试按设计忽略，168 项前端测试通过；Rust 1.89.0 locked / all-targets / all-features 检查、Clippy、格式、ESLint、HTML/CSS/OpenAPI/工具链/文档门禁通过。Web Push 11 项协议与密码学测试全部通过。
- [x] Release 构建、二进制和 Docker 入口脚本 smoke、10 秒 soak（1,516 请求 / 3 份保留备份）、390px / 1440px 浏览器和搜索图片/并发回归全部通过；证据：`cargo build --release --locked`、`scripts/smoke-{release,docker-entrypoint,soak,browser}.sh`、`scripts/smoke-search-browser.mjs`。
- [x] 对正式二进制分别使用 Brotli / gzip 获取 HTML、JS、CSS、OpenAPI，经 curl 独立解压后与源文件逐字节一致；PNG 保持未压缩。更新后 dry-run 复核为 0 个约束内待更新依赖，`reqwest 0.13` 不在本轮范围。
- [!] 本机未安装 Docker，真实镜像构建与容器启动待 CI 复核；入口脚本 smoke 不等同于 Docker 构建验证。
- [!] 真实 Web Push 设备送达仍需已有浏览器订阅与设备确认；协议向量和浏览器页面 smoke 不能替代该验证。
- 该阶段保持 v2.7.6 基线且不发布；后续根据用户授权继续升级 reqwest 与 Alpine，并纳入 v2.7.7。

---

## v2.7.6 Store 恢复与搜索可靠性修复

- [x] 持久化提交取消安全：独立提交任务持有共享保存锁直到写盘和内存状态同步结束，覆盖各 JSON Store；回归测试覆盖提交中取消、随后写入、写盘失败和 Token 撤销。
- [x] 隔离恢复失败关闭：业务 Store 原文件缺失但存在隔离副本时，默认拒绝空数据启动；显式放行设置只对业务 Store 生效，设置文件始终失败关闭；恢复原路径文件后可正常启动。
- [x] 搜索部分结果契约与前端提示：50 秒服务端预算、最多 8 路探测并发；API 保留数组响应并提供完成状态/计数，未知结果不会被误判为失效或完整无结果。
- [x] 反向代理读取超时、API 契约、升级说明与静态资源/PWA 缓存版本同步更新。
- 验证：751 个 Rust 测试通过、2 个网络测试按设计忽略；153 个前端测试通过；格式、Clippy、locked check、Rust 1.89 MSRV、ESLint、CSS/OpenAPI/文档门禁通过。Release build、二进制/Docker 入口 smoke、10 秒 1,698 请求 soak，以及 Chrome 390px / 1440px 浏览器 smoke 通过。
- 验证和云端发布状态以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 与 [v2.7.6 Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.7.6) 为准。

---

## v2.7.5 搜索并发与依赖安全修复

- [x] 搜索探测改为最多 8 路并发并保持原顺序；增加 60 秒服务端总预算，到点返回已完成部分。
- [x] 前端真实参数端到端验证：50 条结果从 114.6 秒降到 15.9 秒，返回结果数一致（33 条）。
- [x] 修复 RUSTSEC-2026-0381 / 0382 / 0386 / 0387：`tokio` 1.53.3、`rustls-webpki` 0.103.16、`webpki-roots` 1.0.11、`p256` 0.14.0（`crypto-bigint` 0.7.6）。
- [x] 555 项库测试 + 182 项集成/性能/兼容测试（合计 737 项）通过，另 2 项网络测试按设计忽略；11 项 Web Push 测试全部通过。Clippy / 格式 / `cargo-deny` / release build / 文档漂移门禁通过。
- [x] Docker 构建阶段固定 Rust 1.97.0，与 `rust-toolchain.toml` 对齐。
- [ ] 升级后用真实浏览器订阅手工发送一条推送并确认设备收到（CI 无法覆盖）。
- 发布说明与升级步骤见 [v2.7.5 升级指南](upgrade-v2.7.5.md)；云端构建与镜像验证结果以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 和 [Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.7.5) 为准。

---

## v2.7.4 依赖维护验证

- [x] 集成 Dependabot #1 / #2 / #4 / #5 / #6；`p256` 0.14（#3）因随机源与公钥编码 API 变化暂缓，保留 0.13.2。
- [x] 定点更新 `rustls` 0.23.46 与 `yoke-derive` 0.8.4；`cargo deny check` 的公告、许可证、来源与重复依赖规则全部通过，不增加审计例外。
- [x] 将最低 Rust 版本修正为 1.89，新增独立 MSRV CI；本地 Rust 1.89.0 的 locked / all-targets / all-features 编译通过。
- [x] 补充北京时间签到 cron 与静态文件 Range 回归；735 项 Rust 测试通过（另 2 项网络测试按设计忽略），147 项前端测试通过，Clippy / ESLint / 格式 / CSS / OpenAPI / 文档门禁通过。
- [x] 本地正式构建、二进制与 Docker 入口 smoke、10 秒持续运行、390px / 1440px 真实浏览器通过；v1.3.0 跨版本升级、v2.7.2 直接升级与回滚均通过。
- 发布说明与升级步骤见 [v2.7.4 升级指南](upgrade-v2.7.4.md)；云端构建与镜像验证结果以 [Actions](https://github.com/hellomrli/my-media-sub/actions) 和 [Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.7.4) 为准。

---

## v2.2.x 摘要（相对 v1.13 规划台账）

- 2.2.0：移除已退休的媒体代理与生成入口，相关设置字段保留兼容。
- 2.2.1–2.2.5：完结/日历/PWA/图片代理/订阅编辑与网盘语义等功能正确性修复。
- 2.2.6：多季 `season_spec`、服务端重命名分组、Telegram 主菜单与会话持久化。
- 2.2.7：Job store 写失败可观测与句柄 poison 恢复；Telegram 搜索上限 10；规划文档对齐。
- 2.2.8：Aria2 单批截断修复为分批提交全部文件。
- 2.2.9：自动转存门槛与 Aria2 提交回退；剧名去 emoji；重命名预览去重。
- 2.2.10：订阅高级规则 UI 去重与布局修复。
- 规划编号 P23+ 未正式立项；以产品目标驱动小版本，不再强制沿用旧 P 序号。

---

## v1.13.1 发布完成

- 发布范围为 P22：完结状态协调、缩略图恢复、Alpine 动态列表稳定性、工作台信息架构和当前架构文档。
- 版本目标为 `1.13.1`，保持 `schema_version: 1`、JSON 单写、OpenAPI 91/103 和单实例管理员模型。
- 在线更新必须发布 annotated tag、GitHub Release、Linux x86_64 归档/SHA256 与完整 `static/`；仅修改 Cargo 版本不足以被更新器发现。
- 必需资料：README 精确 `### 1.13.1`、`CHANGELOG.md（1.13.1 章节）`、`docs/upgrade-v1.13.1.md` 和发布检查清单。
- 本地发布门已通过：434 个 Rust 测试登记（433 通过、1 忽略）、17 个前端测试、OpenAPI 91/103、locked check/Clippy/test、Release build、二进制 smoke、真实浏览器和 Telegram 安全跳过均成功。
- release commit `3aa26e8` 与 annotated tag `v1.13.1` 已推送；GitHub Release 为 latest、非 draft/prerelease。
- Release `29166870806`、main CI `29166870737`、tag Docker `29166870815` 与 main/latest Docker `29166870749` 全部成功。
- Linux x86_64 归档为 7,590,367 bytes，SHA256 `36305c87cfda413c9a8dd2b2b76667bb09c146d036f64cfb8702460585f494b6`；下载后校验、内容清单和云构建二进制 smoke 均通过。

## v1.13.0 发布完成

- 发布范围为 P20–P21：稳定自动化 API、scoped Token、幂等订阅交换，以及 Telegram 安全接入、受控写命令、主动通知交互、审计和限流。
- release commit `6037e6d` 与 annotated tag `v1.13.0` 已推送；GitHub Release 为正式 latest、非 draft/prerelease。
- Release workflow `29163797552` 成功并上传 Linux x86_64 归档与 SHA256；归档为 7,943,501 bytes，SHA256 `849dd9075794e3fcf5b7217ee75338dd651bba67d5052a543e2d35fd4d43d05a`。
- 下载后的云构建归档已重新校验 SHA256、内容清单和真实发布二进制 smoke，包含二进制、完整 `static/`、README、CHANGELOG 和 docs。
- tag Docker `29163797549` 与 main/latest Docker `29163797551` 均成功，发布 `1.13.0`、`1.13`、`latest`、main 和 sha 标签。
- main CI `29163797576` 首次仅在固定端口升级 smoke 出现瞬态 `Address already in use`；无代码变更重跑 attempt 2 后全部步骤成功，包括 426 个 Rust 测试、14 个前端测试、RustSec、release smoke、soak、真实浏览器和 v1.3.0 跨版本升级。
- 本版本保持 `schema_version: 1`、JSON 单写和单实例管理员模型；下一阶段尚未规划。

## v1.12.0 发布完成

- 发布范围为 P17–P19：移动 WebUI、结构化可观测性/诊断，以及备份和 Store 生命周期治理。
- 发布提交 `a03ed7b` 与 tag `v1.12.0` 已推送；GitHub Release 为正式 latest、非 draft/prerelease。
- main CI `29153669598`、Release `29153721307`、tag Docker `29153721316` 和 main/latest Docker `29153669622` 均成功。
- Linux x86_64 归档与 SHA256 已下载复核并通过云编译二进制 smoke；GHCR `1.12.0` 和 `1.12` manifest 指向同一 linux/amd64 镜像。
- 发布继续保持 `schema_version: 1` 和 JSON 单写，不创建 SQLite 或新用户体系；下一步从 P20-01 开始。

## P19 完成交接

- P19 已完成：备份逐项清单、隔离恢复定期验证、外部复制、Store 增长预警、独立保留策略、清理预览与 SQLite 决策门均已落地。
- 当前继续使用 JSON 单写；SQLite 四类阈值未达到时不启动迁移，达到后也只进入 `decision_required`，不自动建库或双写。
- 下一窗口从 P20-01 OpenAPI 路由同步与契约兼容测试开始；未经明确要求不创建 tag 或 Release。

## P18 完成交接

- P18 已完成：HTTP、订阅和 Job 结构化上下文贯通；Prometheus、慢操作、外部依赖延迟、动态日志过滤及只读环境/数据诊断均已落地。
- 管理面新增受 Basic Auth 保护的 `GET /metrics` 和 `GET|PUT /api/observability/log-filter`；诊断页可查看建议并热更新 tracing 过滤规则。
- 下一窗口从 P19-01 备份校验清单与定期可恢复性验证开始；未经明确要求不创建 tag 或 Release。

## v1.11.0 发布后 P17 交接

- v1.11.0 已正式发布：tag `v1.11.0`、GitHub Release、Linux x86_64 压缩包/SHA256 和 GHCR `1.11.0`/`1.11` 镜像均成功。
- main CI `29142009829` 通过审计、Release 构建、二进制/持续运行/真实浏览器/跨版本升级测试；tag Release `29142235784` 与 Docker `29142235785` 成功。
- P17 已完成；重启后从 P18-01 结构化日志关联开始，未经明确要求不创建新 tag 或 Release。
- P17 完整 main CI `29148432381` 已通过前端、格式、编译、Clippy、Rust 测试、RustSec、Release 二进制、持续运行、真实浏览器、Docker/二进制升级测试。

---

## v1.10.0 发布后 P15 交接

- v1.10.0 已正式发布：GitHub Release、Linux x86_64 二进制及 GHCR Docker 镜像均成功。
- 最新 `main` 提交包含 RustSec CI 修复；`quinn-proto` 已升级至 0.11.15，`RUSTSEC-2023-0071` 的临时例外记录于 `docs/security-audit.md`。
- 最新完整 main CI `29138417078` 已通过编译、Clippy、测试、审计、Release 二进制、真实浏览器、持续运行和跨版本升级测试。
- P13、P14、P15 和整个 P16 已完成；P17 尚未开始。
- 重启 Codex 后先执行 `git status --short --branch`，阅读本节，然后从 P17-01 移动端与大列表优化开始。
- 继续冻结第二网盘与多用户计划；未经明确要求不创建新 tag 或 Release。

---

## P13/P14 完成交接（停止于 P15 前）

- P13 已完成：订阅级搜索/排除/偏好词、稳定排序去重、PanSou 退避、候选探测缓存、集数覆盖预览、建议/自动模式、通知审计与回滚。
- P14 已完成：同名冲突策略、安全文件名、最终计划预览、Aria2 幂等查重重试、Jellyfin/Emby/Plex/通用 Webhook 自动刷新。
- P15-01 至 P15-03 已完成；下一步从 P16 通知中心开始。
- 多网盘与多用户仍冻结；不创建 tag/Release，除非用户明确要求。

---

## 最新跨窗口交接（P12 完成后）

- `main` 已与 `origin/main` 同步，当前提交为 `3080208`。
- v1.9.0 已发布；后续 P11–P20 仅作为开发快照推进，未经明确要求不创建 tag/Release。
- P11 稳定性收口已完成：Release/升级/Docker/备份恢复/PWA/真实浏览器/短时持续运行测试均已接入。
- P12 追更准确性已完成：权威文件名语料、可解释识别、多集范围、SP/OVA/OAD、episode_regex 覆盖及缺集/重复集预览。
- 日历周/月/列表项目已支持剧照、季度海报和媒体海报缩略图回退。
- 明确冻结第二网盘和多用户计划；继续聚焦单用户夸克自动化。
- 下一阶段：P15 任务队列与调度可靠性；先实现任务优先级、公平调度和分层并发限制。
- 继续工作前先执行 `git status --short --branch`，不要回退或覆盖已推送成果。

---

## 跨窗口交接摘要（2026-07-11）

> 新窗口继续工作时，先阅读本节和 `P5`；如用户要求先发布已有里程碑，则改读 release checklist，不要仅依赖聊天历史。

### 仓库与提交状态

- 当前开发分支：`main`。
- P0 的稳定性收口、P1 日历、P2 安全自动换源、P3 结构化流水线、P4 前端模块化、P5 后端模块化与性能和 P6 CloudDriveProvider 抽象已组成当前开发基线。
- 正式发布仍需按对应 release checklist 核对版本、CHANGELOG、升级指南、tag、GitHub Release 和 GHCR 镜像。
- 不要执行 `git reset`、`git checkout -- .`、批量覆盖文件或清理未跟踪文件。
- 未经用户明确授权，不创建新的发布 tag 或 GitHub Release。
- `Cargo.toml` / `Cargo.lock` 已统一为 `1.3.0`；README、Release workflow、CHANGELOG、升级指南和架构图也已同步。

### v1.3.0 已完成能力

- 规则文档：`docs/media-calendar.md`。
- 后端模型：`src/models/calendar.rs`，订阅新增兼容字段 `manual_schedule`。
- 纯计算服务：`src/services/media_calendar.rs`。
- API：`src/api/calendar.rs`，路由为 `GET /api/calendar`。
- 前端模块：`static/js/features/calendar.js`。
- 页面：侧边栏“更新日历”，支持周、月、列表三种视图。
- 筛选：状态、媒体类型；API 还支持订阅 ID 和日期范围。
- 操作：订阅详情、立即检查、检查并补集。
- 订阅编辑器：支持开播日期、播出星期、上海时间、周期、首集编号和总集数；关闭手动排期会向 API 发送 `null` 并清除覆盖。
- 发布文档：`CHANGELOG.md（1.3.0 章节）`、`docs/upgrade-v1.3.0.md`、`docs/v1.3.0-release-checklist.md`。
- 架构：`docs/architecture.md` 与 Graphviz SVG/PNG 已更新为 v1.3.0，并包含 Calendar model/service/API、手动排期和前端模块。

### P2 已完成能力

- Rust 后端权威资源质量评分，并通过共享 fixtures 与历史前端算法对齐；
- 搜索结果和 `SourceCandidate` 返回分数、等级、风险、剧集范围、更新时间和推荐理由；
- 自动换源默认关闭并支持仅搜索、最低分、最低分差、连续失效阈值和冷却时间；
- 候选必须通过探测、季度匹配、当前进度覆盖、历史链接和近期失败检查；
- 换源保留进度、已知和转存记录，并提供预览、审计历史和一键回滚；
- 前端新增候选对比、安全条件、策略设置、换源历史和回滚入口；
- 详细规则见 `docs/source-quality.md`。

### P3 已完成能力

- `AutomationEvent` 已覆盖 correlation、订阅、集数、Job、阶段、状态、尝试、消息、错误、metadata 和生命周期时间；
- 固化 source_check、file_filter、version_select、cloud_transfer、rename、aria2、notification 七阶段和七状态状态机；
- `AutomationEventStore` 使用 schema v1、原子写入、`0600`、30/90 天分级保留、5,000 条上限及 subscription/correlation/job 内存索引；
- 同一执行阶段使用稳定事件 ID 原位更新，保留开始时间；摘要会折叠旧式历史状态，已完成任务不会因历史 running 事件被误判为卡住；
- Job 广播、订阅检查、版本选择、转存、重命名、Aria2 和通知路径均写入结构化事件，通知正文仅保留展示职责；
- API 支持事件筛选、自动化摘要、单订阅/单集/单 Job 流水线和失败/取消阶段安全重试；
- WebUI 已在工作台展示成功率、最近失败和卡住阶段，在订阅详情展示事件、耗时、尝试、错误和重试入口；
- 详细契约见 `docs/automation-events.md` 与 `docs/api-contract.md`。

### P5 已完成能力

- subscriptions 与 drive API 已按职责拆为目录模块，现有路由和响应契约保持兼容；
- 四类 Job 已拆为独立 handler，Worker 收缩为分发与生命周期控制；
- SubscriptionStore 支持原子快照变更和批量更新，批量检查真实存储只写一次；
- 新增检查/API 并发上限、同订阅互斥、同批分享探测去重、Job 幂等与安全重启恢复；
- 新增 Aria2 批量上限、HTTP 429/Retry-After 处理和对应一致性测试。

### 已固化的实现决策

- 日历业务时间统一为 `Asia/Shanghai`；当前 Rust 实现使用 UTC+08:00 固定偏移。
- 自然周为周一至周日，跨月和跨年不改变周边界。
- `check_weekdays` 只控制订阅检查任务，绝不用于推导媒体播出日。
- 排期优先级：手动排期 → 逐集元数据 → 下一集元数据 → 发布日期 → 稳定周期推断 → 排期未知。
- 手动排期覆盖展示结果，但不修改原始 `MediaMetadata`。
- API 默认查询当前自然周；`from`/`to` 为闭区间，最多覆盖 367 个自然日。
- 日历复用订阅详情聚合结果，不另外维护 known/transferred/Aria2 状态判定。
- `UpdateSubscriptionRequest` 对 `metadata` 和 `manual_schedule` 使用“字段存在感知”的反序列化，JSON `null` 表示显式清除，缺少字段表示保持不变。
- v1.3.0 不提升持久化 schema；回滚 v1.2.0 可以读取 schema v1，但旧程序重写订阅文件时可能丢弃 `manual_schedule`，完整回滚应恢复升级前备份。

### 最近完整验证证据

```text
scripts/build-css.sh
find static -type f -name '*.js' -print0 | sort -z | xargs -0 -n1 node --check
node --test tests/frontend_*.test.js
cargo fmt --all -- --check
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo build --release
git diff --check
```

- 33 个前端纯函数测试通过，Node runner 的 7 个测试文件全部通过。
- 322 个 Rust 测试已登记：321 个通过，1 个真实网络测试按设计忽略。
- P3 针对性测试覆盖稳定生命周期更新、阶段/状态契约、重启索引、幂等、分级保留、Job 投影、当前状态摘要、单集 API 和安全重试。
- Release 构建通过；当前 Cargo 版本仍为 `1.3.0`。
- 临时 `DATA_DIR` HTTP 烟雾：健康检查、Basic Auth 401、Calendar 默认/筛选/错误参数、静态模块 MIME、手动排期保存/清除和元数据不变均通过。
- 无头 Chrome 1440×1000 与 390×844：周/月/列表成功渲染手动和元数据排期；Alpine 已初始化、`x-cloak` 已移除，无运行时异常、失败请求、HTTP 4xx/5xx 或页面级横向溢出。
- Graphviz SVG/PNG 可由 `architecture.dot` 字节级重现。
- 本地 Release 包 `my-media-sub-v1.3.0-linux-x86_64.tar.gz` 为 5,721,478 bytes，SHA256 为 `7b2de2e2bdeeb975e2ed464f9946aabc9befb9acbfea25030ca8d7b9b796c464`；归档包含二进制、static、README、v1.3.0 CHANGELOG 和完整 docs。

### 重启交接状态

- 用户将重启 Codex 以重置上下文；后续窗口必须从本文件继续，不依赖本轮聊天记录。
- P3 与 P4 已全部完成；P4 将原 5000+ 行 `static/app.js` 收缩为 Alpine 装配层，并完成路由、通知、轮询、stores 和页面模块拆分。
- 不要重复实现 P3，也不要把 P4 标记为完成。
- 未经用户明确授权，仍不得创建 commit、tag 或 push。

### 新窗口的精确下一步

1. 执行 `P5-01-01`：梳理 `src/api/subscriptions.rs` 的职责和现有测试覆盖。
2. 按 crud/status/actions/metadata/source 拆分实现，保持路由和响应结构不变。
3. 先补边界测试，再迁移 handler，避免继续扩大未提交工作树中的回归面。

---

# A. 已完成基线

- [x] `BASE-01` Media Deck 应用壳层、深浅主题和响应式布局。
  - 证据：`static/index.html`、`tailwind/input.css`、`static/styles.css`。
- [x] `BASE-02` 工作台、资源搜索、订阅、网盘、下载、日志、通知和设置页面统一视觉系统。
- [x] `BASE-03` 统一前端请求层 `apiFetch()`、`apiJson()`、`apiData()` 和 `ApiError`。
  - 证据：`static/js/core/api.js`、`tests/frontend_api.test.js`。
- [x] `BASE-04` 时间、容量、速度、时长和百分比格式化模块。
  - 证据：`static/js/core/formatters.js`、`tests/frontend_formatters.test.js`。
- [x] `BASE-05` 搜索结果质量分析、筛选、排序和海报/列表视图。
  - 证据：`static/js/features/search-results.js`、`tests/frontend_search_results.test.js`。
- [x] `BASE-06` 订阅详情、剧集网格、缺集检测、流水线和活动时间线。
  - 证据：`src/services/subscription_status.rs`、`static/js/features/subscription-detail.js`。
- [x] `BASE-07` 网盘面包屑、筛选排序、批量操作和 Aria2 提交。
- [x] `BASE-08` Aria2 任务关联订阅、集数、转存和重命名状态。
- [x] `BASE-09` 设置中心按连接、自动化、命名规则、通知和维护重组。
- [x] `BASE-10` JSON API 成功响应统一为 `{ok:true,data:...}`，应用错误包含 `{ok:false,error,message}`。
  - 证据：`src/api/response.rs`、`src/error.rs`。
- [x] `BASE-11` settings/subscriptions/notifications/jobs/automation_events 使用 `schema_version: 1` 信封并支持旧数据迁移。
  - 证据：`src/store/schema.rs` 及各 Store。
- [x] `BASE-12` CI 自动检查全部前端 JavaScript 并运行前端测试。
- [x] `BASE-13` 当前质量门通过：CSS 构建、JS 语法、前端测试、rustfmt、clippy、Rust 测试、Release 构建和浏览器烟雾测试。
  - 最近证据：33 个前端纯函数测试；322 个 Rust 测试已登记，321 个通过、1 个真实网络测试忽略。

---

# P0. v1.2.0 稳定性收口

## P0-01 持久化计划与进度机制

- [x] `P0-01-01` 创建本路线文件并使用稳定任务编号。
- [x] `P0-01-02` 记录已完成基线、当前执行指针和验证证据。
- [x] `P0-01-03` 本轮实现结束后已更新状态、验证结果和下一任务；后续每轮重复执行。

## P0-02 JSON Store 迁移与失败恢复

- [x] `P0-02-01` 通用 schema 解码、v0→v1 迁移和未来版本拒绝逻辑。
- [x] `P0-02-02` SubscriptionStore：旧裸数组迁移测试。
- [x] `P0-02-03` SubscriptionStore：未来 schema 保留测试。
- [x] `P0-02-04` SubscriptionStore：损坏文件隔离测试。
- [x] `P0-02-05` SubscriptionStore：保存失败不污染内存测试。
- [x] `P0-02-06` SettingsStore：补齐旧格式迁移和未来 schema 保留测试。
- [x] `P0-02-07` NotificationStore：补齐旧格式迁移、未来 schema 保留和损坏隔离测试。
- [x] `P0-02-08` JobStore：补齐旧格式迁移、未来 schema 保留和损坏隔离测试。
- [x] `P0-02-09` 所有版本化数据文件在加载时修复为 `0600`，原子写入由共享工具验证。
- [x] `P0-02-10` schema 迁移前创建一次性 `*.schema-v0.bak`，保留原始字节且不覆盖已有备份。
- [x] `P0-02-11` 四类 Store 均验证保存失败时不会提前污染内存状态。

## P0-03 API 响应一致性

- [x] `P0-03-01` 业务 API 成功响应统一信封。
- [x] `P0-03-02` AppError 统一错误信封。
- [x] `P0-03-03` WebUI 兼容当前、旧信封和历史裸响应。
- [x] `P0-03-04` Basic Auth 401 返回 JSON 错误信封并保留 `WWW-Authenticate`。
- [x] `P0-03-05` CSRF 403 返回 JSON 错误信封。
- [x] `P0-03-06` 认证、CSRF、已知/未知 404、malformed JSON、405 和验证错误均有内容类型与结构断言。
- [x] `P0-03-07` 已审计 API 路由，并在 `docs/api-contract.md` 登记 `/health`、SSE 和 204 例外。

## P0-04 架构和升级文档

- [x] `P0-04-01` `docs/architecture.md` 已更新为 v1.2.0 开发基线。
- [x] `P0-04-02` 已新增 Graphviz 源并重新生成 PNG/SVG，覆盖统一响应、schema、状态聚合和前端模块。
- [x] `P0-04-03` 已新增 `docs/upgrade-v1.2.0.md` 升级、验证和回滚说明。
- [x] `P0-04-04` 已在 API 契约和升级文档明确 `.data` 迁移方式与例外接口。
- [x] `P0-04-05` 已明确旧二进制回滚必须恢复 `.schema-v0.bak` 或完整 DATA_DIR 备份。
- [x] `P0-04-06` 已移除从未启用且未暴露的 `nas_sync_*` 占位字段；旧 JSON 字段可忽略并在保存时清理。

## P0-05 发布准备

- [x] `P0-05-01` 已在 `docs/v1.2.0-release-checklist.md` 整理 6 个逻辑提交边界和交叉文件 staging 规则。
- [!] `P0-05-02` 经用户确认后创建提交；不擅自提交或推送。
- [x] `P0-05-03` 版本已升级到 1.2.0，并同步 Cargo、README、镜像标签示例、升级文档和 Release 工作流。
- [x] `P0-05-04` 已新增 `CHANGELOG.md（1.2.0 章节）` 和 README 1.2.0 Release 正文。
- [x] `P0-05-05` 已完成手工二进制/static 与 Docker 同数据卷的 v1.1.3→v1.2.0→v1.1.3 升级回滚演练。
- [x] `P0-05-06` 已完成 1440/768/390px、深浅主题、8 个主页面共 48 组无头浏览器回归。
- [x] `P0-05-07` 完整质量门、Release 归档、SHA256、内容和工作流校验均通过。

---

# P1. 媒体更新日历（建议 v1.3.0）

## P1-01 规则定义

- [x] `P1-01-01` 定义今日更新、本周待更新、已播未发现、已发现待转存、已转存待下载、完结缺集和排期未知。
- [x] `P1-01-02` 明确上海时区、自然周和跨月/跨年规则。
- [x] `P1-01-03` 明确 `check_weekdays` 仅代表检查计划，不代表播出计划。
- [x] `P1-01-04` 定义元数据、手动排期和推断数据的优先级与可信度。
  - 证据：`docs/media-calendar.md`。

## P1-02 后端模型与服务

- [x] `P1-02-01` 新增 `src/models/calendar.rs`。
- [x] `P1-02-02` 新增纯计算服务 `src/services/media_calendar.rs`。
- [x] `P1-02-03` 从 `MediaMetadata.episodes/next_episode_to_air/release_date` 派生日历。
- [x] `P1-02-04` 合并 known/transferred/Aria2 状态。
- [x] `P1-02-05` 增加手动播出星期、时间、开播日期、周期和总集数覆盖字段。
- [x] `P1-02-06` 保证所有新增字段使用兼容默认值。
  - 证据：`src/models/calendar.rs`、`src/services/media_calendar.rs`；7 个日历服务单元测试。

## P1-03 API

- [x] `P1-03-01` 新增 `GET /api/calendar`。
- [x] `P1-03-02` 支持 from/to/status/media_type/subscription 查询参数。
- [x] `P1-03-03` 返回日历摘要、状态、来源可信度和快捷操作信息。
- [x] `P1-03-04` 增加 API 集成测试和错误参数测试。
  - 证据：`src/api/calendar.rs`、`tests/api_integration.rs`；2 个查询解析测试和 2 个 HTTP 集成测试。

## P1-04 前端

- [x] `P1-04-01` 新增日历导航和 `static/js/features/calendar.js`。
- [x] `P1-04-02` 实现周视图、月视图和紧凑列表。
- [x] `P1-04-03` 实现状态和媒体类型筛选。
- [x] `P1-04-04` 支持跳转订阅详情、立即检查和检查并补集。
- [x] `P1-04-05` 增加日历空状态、未知排期和错误状态。
- [x] `P1-04-06` 增加桌面与移动端浏览器测试。
  - 证据：`static/js/features/calendar.js`、`tests/frontend_calendar.test.js`、`static/index.html`。
  - 浏览器证据：1440×1000 与 390×844 均正确渲染 3 个当周项目（2 个订阅，含手动与元数据排期），Alpine 已初始化，无运行时异常、失败请求或页面级横向溢出。

## P1-05 验收

- [x] `P1-05-01` 覆盖跨时区、跨周、同日多集、未来集数和元数据缺失测试。
- [x] `P1-05-02` 验证手动排期可覆盖元数据但不修改原始元数据。
- [x] `P1-05-03` 发布 v1.3.0 文档和迁移说明。

## P1 最近验证

- 24 个前端单元测试通过。
- 296 个 Rust 测试已登记：295 个通过，1 个真实网络测试按设计忽略。
- CSS 构建、全部 JavaScript 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 通过。
- Calendar HTTP 烟雾覆盖认证、默认/筛选/错误查询、静态模块 MIME、手动排期保存/清除和元数据不变。
- 1440×1000 与 390×844 无头 Chrome 周/月/列表回归通过，无异常、失败请求或页面级横向溢出。
- v1.3.0 Release notes 提取、Graphviz 重现、归档内容和 SHA256 校验通过。

---

# P2. 资源质量评分与安全自动换源（建议 v1.4.0）

## P2-01 后端权威评分

- [x] `P2-01-01` 新增 `src/services/source_quality.rs`。
- [x] `P2-01-02` 迁移清晰度、编码、HDR、音轨、文件数、剧集覆盖、更新时间和风险评分。
- [x] `P2-01-03` 扩展 SourceCandidate：分数、等级、风险、集数范围、更新时间和推荐原因。
- [x] `P2-01-04` 前端改为展示后端评分，仅保留兼容降级分析。
- [x] `P2-01-05` 用共享 fixtures 保证 Rust 与历史前端评分迁移一致。

## P2-02 自动换源策略

- [x] `P2-02-01` 增加自动换源开关、最低分、最低分差、失效次数和冷却时间。
- [x] `P2-02-02` 强制候选探测成功、季度匹配和当前进度覆盖。
- [x] `P2-02-03` 避免历史失效链接和近期失败候选。
- [x] `P2-02-04` 保留进度、已知文件和已转存记录。
- [x] `P2-02-05` 换源后立即检查；失败不清空原状态。

## P2-03 安全与回滚

- [x] `P2-03-01` 默认关闭自动应用，支持“仅搜索”。
- [x] `P2-03-02` 增加换源预览和差异对比。
- [x] `P2-03-03` 增加换源历史与一键回滚上一来源。
- [x] `P2-03-04` 记录审计事件和失败原因。
- [x] `P2-03-05` 增加幂等、冷却和重复换源测试。

## P2-04 前端

- [x] `P2-04-01` 展示当前来源评分和候选对比表。
- [x] `P2-04-02` 展示风险标签、剧集覆盖和推荐理由。
- [x] `P2-04-03` 增加自动换源策略配置、历史和回滚入口。

---

# P3. 结构化领域事件与完整自动化流水线（建议 v1.5.0）

## P3-01 事件模型

- [x] `P3-01-01` 定义 AutomationEvent：correlation/subscription/episode/job/stage/status/attempt/message/error/metadata/time。
- [x] `P3-01-02` 定义 source_check、file_filter、version_select、cloud_transfer、rename、aria2、notification 阶段。
- [x] `P3-01-03` 定义 pending/running/succeeded/skipped/failed/retrying/canceled 状态机。

## P3-02 事件职责与存储

- [x] `P3-02-01` Job 只负责执行，事件负责业务轨迹，Notification 负责用户消息，Metrics 负责统计。
- [x] `P3-02-02` 不再依赖通知文本推断重命名和下载关联。
- [x] `P3-02-03` 实现 JSON 事件存储、条数/时间保留和失败事件延长保留。
- [x] `P3-02-04` 为单订阅和 correlation_id 建立高效内存索引。
- [x] `P3-02-05` 增加重启恢复、重复事件和幂等测试。

## P3-03 流水线 API 与 UI

- [x] `P3-03-01` 新增单订阅、单集和单 Job 流水线接口。
- [x] `P3-03-02` 展示每集当前阶段、耗时、重试和跳过原因。
- [x] `P3-03-03` 支持单步骤安全重试。
- [x] `P3-03-04` 工作台展示最近失败、卡住任务、重试热点和成功率。

证据：`src/models/automation_event.rs`、`src/store/automation_event.rs`、`src/services/automation_events.rs`、`src/api/automation.rs`、`src/services/subscription_check.rs`、`src/services/subscription_status.rs`、`static/js/features/automation-events.js`、`static/app.js`、`static/index.html`、`tests/api_integration.rs`、`tests/frontend_automation_events.test.js`、`docs/automation-events.md`。

最近验证：33 个前端纯函数测试通过；322 个 Rust 测试登记，321 个通过、1 个真实网络测试按设计忽略；CSS、全部 JavaScript 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 通过。

---

# P4. 前端渐进模块化

- [x] `P4-01` `core/api.js`。
- [x] `P4-02` `core/formatters.js`。
- [x] `P4-03` `features/search-results.js`。
- [x] `P4-04` `features/subscription-detail.js`。
- [x] `P4-05` 抽离 `core/router.js`。
- [x] `P4-06` 抽离 `core/notifications.js` 和 Toast。
- [x] `P4-07` 抽离轮询生命周期 `core/polling.js`。
- [x] `P4-08` 抽离 `stores/downloads.js`。
- [x] `P4-09` 抽离 `stores/drive.js`。
- [x] `P4-10` 抽离 `features/updates.js`。
- [x] `P4-11` 抽离设置、工作台和订阅列表模块。
- [x] `P4-12` 将 `app.js` 收缩为 Alpine 装配层，并为纯函数增加 Node 测试。
- [x] `P4-13` 确保页面切换不会遗留轮询器和事件监听器。

证据：`static/js/core/{router,notifications,polling,shell}.js`、`static/js/stores/{downloads,drive,jobs,subscriptions}.js`、`static/js/features/{updates,settings,dashboard,search-page,calendar-page}.js`、`static/app.js`、`tests/frontend_{router,polling,p4_stores,app_modules}.test.js`。

最近验证：43 个前端 Node 测试通过；`app.js` 从 5000+ 行收缩为 40 行装配层；路由保留 tab/settings/subscription URL、历史前进后退和旧设置 tab 别名；页面切换会停止搜索、在线更新、下载和通知轮询，应用销毁会统一停止轮询、移除 `popstate`/快捷键监听并关闭 Job EventSource。

---

# P5. 后端模块化与性能

## P5-01 API 拆分

- [x] `P5-01-01` 拆分 subscriptions：crud/status/actions/metadata/source。
- [x] `P5-01-02` 拆分 drive：browse/actions/aria2/automation。
- [x] `P5-01-03` 保持现有路由、响应结构和测试不变。

证据：`src/api/subscriptions/{crud,status,actions,metadata,source}.rs`、`src/api/drive/{browse,actions,aria2,automation}.rs`；原 `subscriptions.rs`、`drive.rs` 已由目录模块替代，API 集成测试保持通过。

## P5-02 Job Handler

- [x] `P5-02-01` 将 ManualTransfer 拆为独立 handler。
- [x] `P5-02-02` 将 SubscriptionTransfer 拆为独立 handler。
- [x] `P5-02-03` 将 MetadataScrape 拆为独立 handler。
- [x] `P5-02-04` 将 PushDispatch 拆为独立 handler。
- [x] `P5-02-05` Worker 只保留分发、状态、取消、错误和事件记录。

证据：`src/jobs/worker/{manual_transfer,subscription_transfer,metadata_scrape,push_dispatch}.rs`；`src/jobs/worker.rs` 负责队列消费、类型分发、运行状态、取消判断、panic/错误收口和通用通知记录。

## P5-03 批量持久化

- [x] `P5-03-01` 为 SubscriptionStore 增加 update_many/mutate_snapshot 能力。
- [x] `P5-03-02` 批量检查只落盘一次。
- [x] `P5-03-03` 写入成功后才更新内存，失败不产生部分状态。
- [x] `P5-03-04` 增加落盘次数和并发一致性测试。

证据：`SubscriptionStore::from_snapshot/mutate_snapshot/update_many/save_count`；批量检查先在内存快照并发执行，再以一次 `update_many` 提交；覆盖单次落盘、保存失败不污染内存/磁盘和并发不丢失互不相交更新的测试。

## P5-04 并发与幂等

- [x] `P5-04-01` 增加订阅检查和外部 API 最大并发配置。
- [x] `P5-04-02` 同一订阅互斥、同一分享链接去重。
- [x] `P5-04-03` 增加 Job 幂等键和重启重复任务保护。
- [x] `P5-04-04` 增加 Aria2 批量提交限制和上游限速处理。

证据：设置新增 `subscription_check_max_concurrency`、`external_api_max_concurrency` 和 `aria2_batch_submit_limit`；批量检查以两项并发上限的较小值执行，同一订阅使用弱引用命名锁互斥，同批相同分享链接共享探测缓存；Job 持久化幂等键并只允许一个同键 queued/running 任务，重启按创建顺序恢复、跳过重复 queued 任务和 interrupted 任务的重复副本；Aria2 API/自动提交均限制批量，夸克探测和转存客户端统一将 HTTP 429 映射为 `rate_limited` 并保留 `Retry-After` 提示。

最近验证：43 个前端 Node 测试通过；334 个 Rust 测试登记，333 个通过，1 个真实 PanSou 网络测试按设计忽略；全部 JavaScript 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 通过。

---

# P6. CloudDriveProvider 抽象

- [x] `P6-01` 定义 probe/list/find/ensure/transfer/rename/delete/download_info/health 能力。
- [x] `P6-02` 新增 Quark Provider 适配器，保持现有行为。
- [x] `P6-03` 业务 Service 不再直接依赖 QuarkSaveClient。
- [x] `P6-04` 新增 Mock Provider，用于检查、转存和失败测试。
- [x] `P6-05` 让 `cloud_type` 真正选择 Provider。
- [x] `P6-06` 将签到保留为夸克专属扩展能力。
- [!] `P6-07` 只有出现明确需求后才增加阿里云盘、115 等第二 Provider。

---

# P7. 备份、诊断、可观测性与安全

## P7-01 备份恢复

- [x] `P7-01-01` 下载完整 DATA_DIR 业务数据备份。
- [x] `P7-01-02` 定时备份、保留最近 N 份和磁盘空间保护。
- [x] `P7-01-03` 恢复前预览、schema 校验和当前快照。
- [x] `P7-01-04` 恢复后安全重启及路径穿越防护。

## P7-02 诊断与指标

- [x] `P7-02-01` 增加脱敏诊断页和诊断包导出。
- [x] `P7-02-02` 展示版本、schema、数据大小、队列、调度器和外部服务状态。
- [x] `P7-02-03` 增加 request_id/correlation_id。
- [x] `P7-02-04` 扩展检查耗时、转存耗时、失败阶段、队列长度、自动换源和备份指标。

## P7-03 安全

- [x] `P7-03-01` 登录失败频率限制。
- [x] `P7-03-02` 密码强度和默认密码风险提示。
- [x] `P7-03-03` 全链路敏感字段日志脱敏。
- [x] `P7-03-04` 引入 CSP，并把首页内联主题脚本移到外部文件。
- [x] `P7-03-05` 增加依赖安全检查和 HTTPS 反向代理文档。
- [x] `P7-03-06` 恢复、删除和批量危险操作强化确认。

---

# P8. PWA 与移动端（建议 v1.7.0）

- [x] `P8-01` 新增 manifest、图标和 service worker。
- [x] `P8-02` HTML network-first，静态资源 stale-while-revalidate。
- [x] `P8-03` `/api/*` network-only，不缓存敏感业务数据。
- [x] `P8-04` 增加安装入口和新版本缓存更新提示。
- [x] `P8-05` 增加今日更新、缺集、失败任务、检查全部、下载进度和签到快捷入口。
- [x] `P8-06` 覆盖 Basic Auth、离线壳层、缓存升级和 390px 测试。

---

# P9. JSON 优化与 SQLite 决策

- [x] `P9-01` 增加数据文件大小、解析耗时和写入耗时监控。
- [x] `P9-02` 增加历史保留、压缩/清理和内存索引。
- [x] `P9-03` 构造 500 订阅、10,000 Job、10,000 通知/事件性能基线。
- [x] `P9-04` 仅在数百订阅、数万历史、数十 MB 文件或复杂查询出现时启动 SQLite 迁移。
- [x] `P9-05` SQLite 迁移必须保留 JSON、可重复执行、可校验、失败可回滚且不长期双写。

---

# P10. 可选功能池

- [x] `P10-01` Telegram 主动控制：已由 **P21** 完整实现（long polling / webhook、白名单、二次确认、限流、审计、写命令与幂等）。本条目曾长期停留在「需产品决策」，实为陈旧记录——决策早已做出并落地，见 P21 与 `docs/telegram-bot.md`。
- [!] `P10-02` NAS 同步：若保留则实现独立 Job、预览、防误删和下载完成关联；否则移除死配置。
- [!] `P10-03` 第二云盘 Provider。
- [x] `P10-04` 浏览器 Push。
- [x] `P10-05` Webhook。
- [x] `P10-06` OpenAPI 文档。
- [x] `P10-07` 数据导入导出、订阅标签和自定义首页组件。
- [!] `P10-08` 多用户权限，仅在单用户自用定位发生变化后评估。

---

# Q. 全程质量门

每个任务完成前，根据影响范围执行对应检查；每个发布里程碑必须全部执行：

> **2026-09-21 核对**：下列门禁已全部接入 `.github/workflows/ci.yml`（v2.7.2）。
> 之前这一整段都是未勾选状态，但 CI 实际上早已在跑——这正是「文档落后于代码」的
> 典型表现，因此在这里逐项标注对应步骤。

- [x] `Q-01` 样式产物新鲜度。**改为 `scripts/check-css-classes.py`**：它不需要
  Tailwind CLI（CI 里没有该二进制），通过「被引用的类名是否都有对应选择器」同时
  抓住产物过期与类名拼写错误，已用修复前的产物验证会失败。
- [x] `Q-02` 所有 `static/**/*.js` 执行 `node --check` — CI「Check frontend JavaScript」。
- [x] `Q-03` `node --test tests/frontend_*.test.js` — 同上步骤。
- [x] `Q-04` `cargo fmt --all -- --check` — CI「Check formatting」。
- [x] `Q-05` `cargo clippy --all-targets --all-features --locked -- -D warnings` — CI「Run clippy」。
- [x] `Q-06` `cargo test --all --locked` — CI「Run tests」。
- [x] `Q-07` `cargo build --release --locked` — CI「Build release binary」。
- [x] `Q-08` `git diff --check` — CI「Check whitespace errors」。
- [x] `Q-09` HTTP API 与静态资源烟雾测试 — CI「Smoke test release binary」+「Smoke test Docker entrypoint」。
- [x] `Q-10` 无头 Chrome：Alpine 初始化、无异常、无控制台错误 — CI「Real browser 390px and PWA shell smoke」。
- [x] `Q-11` 1440/390px 真实浏览器与 PWA 壳层回归 — 同上。**深浅主题回归未单独断言**：
  由 `tests/frontend_ux.test.js` 覆盖主题偏好的解析与持久化，视觉层面仍靠人工检查。
- [x] `Q-12` 真实网络测试只做手动检查，不进入默认 CI — 2 项联网测试标注 `#[ignore]`，
  另有可选的真实 Telegram 沙箱 smoke（`scripts/smoke-telegram.sh`，需配 Secret）。

> 新增门禁（v2.7.2）：`Q-13` `cargo deny check`（许可证 / 依赖来源 / 重复依赖）、
> `Q-14` 文档散文漂移（`scripts/check-doc-drift.py`）、`Q-15` 覆盖率报告
> （`cargo llvm-cov --lib --summary-only`，只报告不设阈值）、
> `Q-16` DOM 安全与无障碍静态断言（`tests/frontend_dom_safety.test.js`）。

## 每次进度回写模板

```text
完成任务：P?-??-??
代码证据：文件/接口
测试证据：命令与结果
文档更新：文件
遗留风险：无 / 描述
下一任务：P?-??-??
```

---

# 进度记录

## 2026-07-10 — P0 第一批稳定性收口

完成任务：`P0-01`、`P0-02`、`P0-03`

代码证据：

- `docs/roadmap.md`：完整持久化计划和执行指针；
- `src/store/schema.rs`：迁移前一次性原始备份；
- `src/store/settings.rs`、`subscription.rs`、`notification.rs`、`src/jobs/store.rs`：权限修复、迁移/未来版本/损坏/保存失败测试；
- `src/error.rs`、`src/api/mod.rs`：认证、CSRF、未知 API 和框架拒绝统一 JSON；
- `docs/api-contract.md`：响应契约、错误代码和例外登记；
- `tests/api_integration.rs`：401、403、404、405、malformed JSON、SSE、静态资源和 204 测试。

测试证据：

- 全部 JavaScript 语法检查和 19 个前端单元测试通过；
- rustfmt、clippy `-D warnings` 和 Release 构建通过；
- 281 个 Rust 测试通过，1 个真实网络测试按设计忽略；
- API 集成测试 20/20 通过；
- 迁移备份保留原始字节并使用 `0600`；
- 未来 schema 内容不变且不被隔离；
- 保存失败后内存状态保持不变。

遗留风险：

- 当前工作树仍较大且未拆分提交；
- v1.2.0 架构图、升级说明、版本号和发布验证尚未完成。

下一任务：`P0-04-01` 更新 `docs/architecture.md`。

## 2026-07-10 — P0 架构与升级文档收口

完成任务：`P0-04`

代码和文档证据：

- `docs/architecture.md`：更新为 v1.2.0 开发基线，补充 HTTP、前端、Store、Job、状态聚合和在线更新流程；
- `docs/architecture.dot`：可重复生成的 Graphviz 源文件；
- `docs/architecture.svg`、`docs/architecture.png`：重新生成的当前架构图；
- `docs/upgrade-v1.2.0.md`：升级前备份、数据/API 迁移、三种升级方式、验证和 v1.1.x 回滚步骤；
- `src/models/settings.rs`、`src/api/settings.rs`：删除未使用的 `nas_sync_*` 占位配置；
- 兼容测试证明旧 JSON 中的 NAS 字段会被忽略且不会再次持久化。

测试证据：

- 架构 SVG/PNG 可由 `architecture.dot` 字节级重现；
- rustfmt、clippy `-D warnings`、完整 Rust 测试和 Release 构建通过；
- 284 个 Rust 测试通过，1 个真实网络测试按设计忽略；
- `git diff --check` 通过。

遗留风险：

- v1.2.0 版本号、CHANGELOG、README 版本正文和镜像标签尚未更新；
- 当前大工作树尚未整理为逻辑提交；
- 二进制/Docker 的真实升级和回滚演练仍待执行。

下一任务：`P0-05-01` 整理逻辑提交清单。

## 2026-07-10 — v1.2.0 Release Candidate 准备完成

完成任务：`P0-05-01`、`P0-05-03` 至 `P0-05-07`

代码和发布证据：

- `docs/v1.2.0-release-checklist.md`：6 个逻辑提交边界、版本同步、工作流和发布验证清单；
- `Cargo.toml`、`Cargo.lock`：版本 1.2.0；
- `CHANGELOG.md（1.2.0 章节）`、README `### 1.2.0`：完整更新内容和可提取 Release notes；
- `.github/workflows/ci.yml`：all-targets/all-features check、clippy 和完整测试；
- `.github/workflows/release.yml`：tag/Cargo 版本校验、前端测试、rustfmt、clippy、完整测试及 docs/CHANGELOG 归档；
- 本地 Release 包：`my-media-sub-v1.2.0-linux-x86_64.tar.gz`，约 5.2 MiB；
- SHA256：`1cd9b4465355f765b34d6e4542d88446232fcb43f902192e3d8b0a221c24f9bd`。

验证证据：

- CSS、全部 JS 语法、19 个前端测试、rustfmt、all-targets/all-features check、clippy 和完整 Rust 测试通过；
- 284 个 Rust 测试通过，1 个真实网络测试按设计忽略；
- Release 归档包含二进制、static、README、CHANGELOG 和 docs，SHA256 校验通过；
- v1.1.3 裸 JSON → v1.2.0 schema v1：4 个迁移备份内容和 `0600` 权限验证通过；
- 手工二进制/static 回滚到 v1.1.3 后版本、订阅数量和文件哈希一致；
- v1.1.3 Docker → v1.2.0 Docker → v1.1.3 Docker 使用同一数据卷回滚通过；
- v1.2.0 新镜像健康检查、认证 API 和数据卷权限通过；
- 48 组桌面/平板/移动端、深浅主题和主页面检查无横向溢出、异常、控制台错误或失败请求。

待用户授权：

- `P0-05-02` 创建逻辑提交、tag 和 push；
- 未获授权前不会执行这些 Git 写操作。

下一任务：`P1-01-01` 开始媒体更新日历规则定义。

## 2026-07-10 — v1.3.0 Release Candidate 准备完成

完成任务：`P1-05-03`，P1 媒体更新日历全部完成

代码、文档和发布证据：

- `CHANGELOG.md（1.3.0 章节）`：日历能力、API、排期规则、兼容性和升级注意事项；
- `docs/upgrade-v1.3.0.md`：v1.2.0/v1.1.x 升级差异、备份、验证和回滚；
- `docs/v1.3.0-release-checklist.md`：P1 逻辑提交边界、版本同步、工作流和发布验证；
- `Cargo.toml`、`Cargo.lock`、README：版本、镜像/tag 示例和 `### 1.3.0` Release 正文统一；
- `.github/workflows/release.yml`：校验精确 README 版本小节、CHANGELOG 和升级文档，精确提取 Release notes；
- `docs/architecture.md`、`.dot`、`.svg`、`.png`：v1.3.0 Calendar model/service/API、手动排期和前端模块架构；
- 本地 Release 包：`my-media-sub-v1.3.0-linux-x86_64.tar.gz`，5,721,478 bytes；
- SHA256：`7b2de2e2bdeeb975e2ed464f9946aabc9befb9acbfea25030ca8d7b9b796c464`。

验证证据：

- 24 个前端测试通过；296 个 Rust 测试已登记，295 个通过、1 个真实网络测试按设计忽略；
- CSS、全部 JS 语法、rustfmt、cargo check、clippy、完整测试、Release 构建和 `git diff --check` 通过；
- 临时服务健康检查、认证、Calendar API、静态模块、手动排期清除与元数据保持不变通过；
- 1440×1000 和 390×844 周/月/列表浏览器回归通过，无异常、失败请求、4xx/5xx 或页面级横向溢出；
- Graphviz 产物字节级可重现；Release notes、归档内容和 SHA256 校验通过。

待用户授权：

- 按 v1.2.0 与 v1.3.0 release checklist 整理当前大工作树的逻辑提交；
- 创建 v1.3.0 release commit、tag、push 和 GitHub Release；
- 未获授权前不会执行这些 Git 写操作。

下一任务：`P2-01-01` 新增 `src/services/source_quality.rs`。

## 2026-07-10 — P2 资源质量评分与安全自动换源完成

完成任务：`P2-01` 至 `P2-04`

代码和文档证据：

- `src/models/source_quality.rs`、`src/services/source_quality.rs`：0–100 后端权威评分、等级、标签、风险、剧集范围、更新时间和推荐理由；
- `tests/fixtures/source_quality.json`：Rust 与历史前端共用评分 fixtures；
- `SourceCandidate.quality`、搜索 API `quality`：新增字段使用兼容默认值；
- `Settings`：自动换源总开关、仅搜索/自动应用模式、最低分、最低分差、连续失效阈值和冷却时间；
- `SubscriptionSourceSwitchService`：候选探测评分、安全预览、季度/进度覆盖、历史与近期失败过滤、最高分候选选择、审计和回滚；
- `SubscriptionCheckService`：连续失效计数、冷却期候选复用、默认仅搜索和满足策略后的自动应用与立即检查；
- `src/api/subscription_source.rs`：候选预览、应用、历史和回滚 API；
- `static/js/features/source-switch.js` 与换源弹窗：候选评分对比、风险、覆盖、预览、策略设置、历史和回滚入口；
- `docs/source-quality.md`、`docs/api-contract.md`：评分和安全换源契约。

验证证据：

- 30 个前端纯函数测试通过；
- 303 个 Rust 测试登记时全部业务测试通过，真实 PanSou 网络测试按设计忽略；
- Rust/Node 共享 fixtures 的分数、等级、清晰度、视频/剧集数和风险完全一致；
- API 集成测试覆盖预览、手动应用、进度保持、历史、回滚和策略参数钳制；
- 单元测试覆盖历史/近期失败过滤、冷却、重复应用、最高分自动选择和回滚；
- 1440×1000 与 390×844 无头 Chrome 验证候选评分、预览、安全条件、自动换源设置，无异常、失败请求或页面级横向溢出；
- JavaScript 语法、rustfmt、clippy `-D warnings`、完整 Rust 测试和 `git diff --check` 通过。

下一任务：`P3-01-01` 定义 `AutomationEvent`。



## 2026-07-10 — P3 结构化领域事件与完整自动化流水线完成

完成任务：`P3-01` 至 `P3-03`

代码和文档证据：

- `src/models/automation_event.rs`：八阶段、七状态状态机和完整 `AutomationEvent` 契约；
- `src/store/automation_event.rs`：schema v1、原子持久化、权限修复、分级保留、幂等和三类内存索引；
- `src/services/automation_events.rs`：稳定生命周期更新、Job 广播投影、转存后 rename/Aria2/notification 结果投影；
- `src/services/subscription_check.rs`：source_check、file_filter、version_select 结构化事件和 correlation 传递；
- `src/api/automation.rs`：事件查询、当前状态摘要、单订阅/单集/单 Job 流水线及安全重试；
- `src/services/subscription_status.rs`：结构化事件优先覆盖旧通知 metadata 降级，不解析通知正文；
- `static/js/features/automation-events.js`、`static/app.js`、`static/index.html`：工作台健康摘要、订阅事件视图、耗时和重试入口；
- `docs/automation-events.md`、`docs/api-contract.md`：职责、状态机、保留、API 和安全重试契约。

本轮补强：

- Job 和订阅阶段改用稳定事件 ID 原位更新，避免历史 running 事件造成永久“卡住”；
- Store 状态更新保留 `created_at`/`started_at`，可正确计算执行耗时；
- 自动化摘要按 correlation/订阅/集数/阶段折叠当前结果，同时兼容旧式多状态事件；
- Job 广播接收 Lagged 后继续投影，不因一次拥塞永久退出；
- 单订阅流水线新增 `episode` 筛选；同步重试保证最终落到 succeeded/failed，Job 重试保留新任务关联；
- PushDispatch payload 继承 correlation/subscription 上下文，转存结果投影用户通知阶段。

验证证据：

- 33 个前端纯函数测试通过，Node runner 7/7 测试文件通过；
- 322 个 Rust 测试登记，321 个通过，1 个真实 PanSou 网络测试按设计忽略；
- CSS 构建、全部 JavaScript 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 全部通过。

当时下一任务：`P4-05`；现已由后续 P4 完成记录取代。


## 2026-07-10 — Codex 重启交接（已被后续完成记录取代）

- 该恢复点已完成；当前以文首执行指针和后续“P4 前端渐进模块化完成”记录为准。
- 仍需保留当前未提交工作树，不执行 reset、批量覆盖、清理未跟踪文件、commit、tag 或 push。

## 2026-07-10 — P4 前端渐进模块化完成

完成任务：`P4-05` 至 `P4-13`

代码和文档证据：

- `static/js/core/router.js`：纯路由规范化、URL 序列化、History state、旧设置 tab 别名和页面副作用装配；
- `static/js/core/notifications.js`：通知中心状态、Toast、安全类型归一化和轮询入口；
- `static/js/core/polling.js`：命名轮询器、事件监听器和外部资源的统一生命周期注册表；
- `static/js/stores/downloads.js`、`drive.js`、`jobs.js`、`subscriptions.js`：按领域抽离 Alpine state/getter/action；
- `static/js/features/updates.js`、`settings.js`、`dashboard.js`、`search-page.js`、`calendar-page.js`：页面功能模块；
- `static/js/core/shell.js`：初始化、主题、全局快捷键和刷新装配；
- `static/app.js`：仅保留 descriptor-safe store 组合和 `app()` 暴露；
- `static/index.html`：按依赖顺序加载模块，移除重复的显式 `x-init`，依赖 Alpine `init()/destroy()` 生命周期。

验证证据：

- 43 个前端 Node 测试通过，其中新增路由、轮询注册表、下载/网盘/更新/通知纯函数、装配层和页面切换清理测试；
- 322 个 Rust 测试登记，321 个通过，1 个真实 PanSou 网络测试按设计忽略；
- CSS 构建、全部 `static/**/*.js` 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 全部通过；
- 真实服务静态模块均返回 `text/javascript`；无头 Chrome 中 Alpine 初始化完成、`x-cloak` 移除、History route 为 dashboard、无运行时异常或控制台错误；
- dashboard→search→dashboard 切换时，通知轮询从注册表移除后只恢复一个实例，`popstate`、全局快捷键和 Job EventSource 始终各保留一个；
- 页面切换先停止离开页面的搜索和在线更新轮询，再启动目标页面副作用；重复注册同名 timer/listener/resource 会先清理旧实例，应用销毁统一关闭全部资源。

下一任务：`P5-01-01` 拆分 subscriptions API。



## 2026-07-11 — P5 后端模块化与性能完成

完成任务：`P5-01` 至 `P5-04`

代码和测试证据：

- API：`src/api/subscriptions/`、`src/api/drive/`；
- Job：`src/jobs/worker/`、`src/jobs/{model,store,queue}.rs`；
- 批量持久化：`src/store/subscription.rs`、`src/services/subscription_check.rs`；
- 并发与限速：`src/models/settings.rs`、`src/api/settings.rs`、`src/api/drive/aria2.rs`、`src/clients/{mod,quark,quark_save}.rs`；
- 测试覆盖原子批量提交、保存失败回滚、并发更新、同订阅互斥、同链接探测去重、Job 活跃幂等、重启去重、Aria2 上限和上游 429。

验证证据：

- 43 个前端 Node 测试通过；334 个 Rust 测试登记，333 个通过，1 个真实 PanSou 网络测试按设计忽略；
- 全部 JavaScript 语法、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 通过。

下一任务：`P6-01` 定义 CloudDriveProvider 能力边界。

## 2026-07-11 — P6 CloudDriveProvider 抽象完成

完成任务：`P6-01` 至 `P6-06`；`P6-07` 按约束继续保持待产品需求状态。

代码和测试证据：

- `src/providers/mod.rs`：定义 `probe/list/find/ensure/transfer/rename/delete/download_info/health` 对象安全能力边界、通用文件/下载/健康数据和 `CloudDriveProviderRegistry`；
- `src/providers/quark.rs`：用现有 `QuarkShareProbe` / `QuarkSaveClient` 实现 Quark Provider，保留递归探测、手动整分享转存、订阅选择性转存、目录、重命名、删除和下载直链行为；
- `src/services/{subscription_check,subscription_transfer}.rs` 与 `src/jobs/worker/manual_transfer.rs`：业务检查、自动转存、重命名、同步下载和手动转存通过 Provider 能力调用，不再直接依赖 `QuarkSaveClient`；
- `src/providers/mock.rs`：提供可注入探测结果、目录项、转存记录和按操作失败注入；检查与转存 Service 测试证明 `cloud_type=mock` 会选择注入 Provider；
- `src/api/subscriptions/crud.rs`：创建和更新时规范化并校验 `cloud_type`，空值兼容为 `quark`，未知 Provider 提前返回稳定校验错误；
- `src/services/quark_signin.rs`：签到继续作为夸克专属服务直接使用夸克扩展 API，不进入通用 CloudDriveProvider 能力面；
- 未新增阿里云盘、115 等第二 Provider，遵守 `P6-07` 的需求门槛。

验证证据：

- 343 个 Rust 测试登记，342 个通过，1 个真实 PanSou 网络测试按设计忽略；
- `cargo check --all-targets --all-features`、`cargo clippy --all-targets --all-features -- -D warnings`、完整 Rust 测试、rustfmt 和 `git diff --check` 通过。

下一任务：`P7-01-01` 定义并实现完整 DATA_DIR 业务数据备份。

## 2026-07-11 — P7 备份、诊断、可观测性与安全完成

完成任务：`P7-01` 至 `P7-03`。

代码和文档证据：

- `src/services/backup.rs`、`src/api/backup.rs`：完整 DATA_DIR 自描述 JSON 归档、Base64 内容、逐文件 SHA-256、格式/schema/大小校验、定时备份、保留策略、存储预算、恢复前快照、原子写入、保留路径与符号链接防护以及恢复后重启标记；
- `src/api/diagnostics.rs`、`static/js/features/diagnostics.js`：脱敏诊断 API、诊断包导出和 WebUI 系统诊断页，展示版本、schema、数据大小、队列、调度器、外部服务配置状态、备份、指标和密码风险；
- `src/api/mod.rs`：请求/关联 ID、安全日志、五次失败/60 秒认证限速、`Retry-After`、CSP、nosniff、iframe/referrer/permissions 安全头；
- `src/utils/metrics.rs`：检查/转存耗时、失败阶段、队列深度、换源和备份/恢复指标；
- `src/utils/mod.rs`、`src/error.rs`：错误和已识别 URL/query/header 敏感字段统一脱敏；
- `static/js/theme-init.js`：首页主题初始化移出内联脚本，CSP 下不再需要 `script-src unsafe-inline`；
- 网盘单项/批量删除要求匹配 ID/数量的确认文本，订阅删除要求确认参数匹配订阅 ID，恢复要求精确输入 `RESTORE DATA`；
- `.github/workflows/ci.yml` 增加 RustSec 依赖审计；`docs/https-reverse-proxy.md` 增加 HTTPS、可信代理、备份敏感性和安全部署说明；README、环境变量和 API 契约同步更新。

验证证据：

- 351 个 Rust 测试登记，350 个通过，1 个真实 PanSou 网络测试按设计忽略；新增备份往返/保留/篡改/路径穿越、密码风险、认证限速、安全头、request/correlation ID、诊断和备份 API 集成测试；
- 11 个前端 Node 测试通过，全部 `static/**/*.js` 语法检查通过；
- rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试和 `git diff --check` 通过。

下一任务：`P8-01` 新增 manifest、图标和 service worker。

## 2026-07-11 — P8 PWA 与移动端完成

完成任务：`P8-01` 至 `P8-06`。

代码和文档证据：

- `static/manifest.webmanifest`、`static/icons/`：standalone Manifest、192/512/maskable PNG 图标以及今日更新、缺集、失败任务、检查全部、下载进度和夸克签到六类快捷入口；
- `static/service-worker.js`、`static/js/pwa-policy.js`：版本化应用壳层、HTML network-first、静态资源 stale-while-revalidate、旧缓存清理和可独立测试的请求分类/响应缓存策略；
- `/api/*`、`/health`、跨域请求和非 GET 请求始终 network-only；401/403、非 200、`private` 和 `no-store` 响应永不缓存；
- `static/js/features/pwa.js`：Service Worker 注册、认证后缓存预热、安装提示、在线/离线状态、新 Worker 更新提示、`SKIP_WAITING` 和快捷动作复用；
- `static/index.html`、`tailwind/input.css`：安装入口、更新/离线横幅、六项快捷面板和 390px 专用布局；
- `src/api/mod.rs`：Service Worker 返回 `no-cache` 和根 scope 许可；Manifest、Worker 和图标继续受 Basic Auth 保护；
- `tests/frontend_pwa.test.js`、`tests/api_integration.rs`：覆盖缓存分类、敏感路由、Basic Auth 401 不缓存、离线壳层、版本清理、Manifest 快捷入口、Service Worker 响应头和 390px 合同；
- `docs/pwa.md`：安装、缓存安全、更新、移动端和故障排查说明。

验证证据：

- 352 个 Rust 测试登记，351 个通过，1 个真实 PanSou 网络测试按设计忽略；
- 12 个前端 Node 测试通过，全部 `static/**/*.js` 语法检查通过；
- Tailwind CSS 重建、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试和 `git diff --check` 通过。

下一任务：`P9-01` 增加 JSON Store 大小、解析耗时和写入耗时监控。

## 2026-07-11 — P9 JSON 优化与 SQLite 决策完成

完成任务：`P9-01` 至 `P9-05`；当前规模未触发 SQLite，按门槛继续使用 JSON。

代码和文档证据：

- `src/store/schema.rs`、`src/utils/mod.rs`、`src/utils/metrics.rs`：统一采集 Store 当前大小、读写次数/字节数、解析/写入耗时和失败；业务 Store 改为紧凑 JSON；
- `src/store/{subscription,notification,automation_event,settings}.rs`、`src/jobs/store.rs`：显式历史保留、手动整理接口以及紧凑重写；订阅检查 30、换源/历史链接 50、通知 300、Job 500、自动化事件 30/90 天且最多 5,000；
- `SubscriptionStore` 和 `JobStore` 新增 ID 内存索引；AutomationEventStore 继续维护订阅、correlation ID 和 Job ID 索引；
- `src/api/storage.rs`：`POST /api/storage/compact` 重新应用保留策略并改写所有业务 Store；
- `src/services/storage.rs`、`src/api/diagnostics.rs`：500 订阅、10,000 历史、32 MiB 文件和复杂查询门槛；诊断页展示逐 Store I/O 与 SQLite 决策；
- `tests/json_performance.rs`：500 订阅和各 10,000 条 Job/通知/自动化事件的序列化、解析、大小和索引基线；
- 压力样本最大单 Store 约 2.68 MiB，紧凑序列化约 2.63–103.03 ms，解析约 2.30–96.58 ms；
- `SqliteMigrationContract` 固化保留 JSON、可重复导入、计数/校验和验证、切换前回滚和禁止长期双写；实际规模未过门槛，因此不创建 SQLite 文件；
- `docs/storage-scaling.md`：记录基线、生产保留上限、迁移门槛和未来迁移状态机。

验证证据：

- 357 个 Rust 测试登记，356 个通过，1 个真实 PanSou 网络测试按设计忽略；
- 12 个前端 Node 测试通过，全部 `static/**/*.js` 语法检查通过；
- Tailwind CSS 重建、rustfmt、all-targets/all-features check、clippy `-D warnings`、完整 Rust 测试、Release 构建和 `git diff --check` 通过。

下一任务：`P10-04` 评估并实现浏览器 Push。

## 2026-07-11 — P10 可直接实施功能完成

完成任务：`P10-04` 至 `P10-07`。`P10-01/02/03/08` 继续保持产品决策门禁。

代码和文档证据：

- Browser Push：标准 VAPID P-256 密钥自动生成、PushSubscription 持久化、RFC Web Push 加密发送、Service Worker `push`/`notificationclick`、浏览器权限与订阅开关；
- Webhook：最多 5 个 HTTP(S) 目标、统一事件 JSON、可选 HMAC-SHA256 `X-Media-Sub-Signature-256` 签名，并纳入现有重试/推送报告；
- OpenAPI：`static/openapi.json` 提供 OpenAPI 3.1 契约，`/api-docs.html` 提供无第三方脚本的受保护查看页；
- 数据导入导出复用完整 DATA_DIR 备份、预览和恢复闭环；订阅新增最多 20 个规范化标签；`dashboard_widgets` 支持 API 配置首页快捷区、Hero、KPI、媒体库和运维组件；
- 测试覆盖 VAPID 密钥兼容、OpenAPI、Browser Push 状态和标签去重。

验证：359 个 Rust 测试登记，358 个通过，1 个真实 PanSou 网络测试按设计忽略；12 个前端 Node 测试、CSS 构建、JS 语法、rustfmt、clippy `-D warnings` 和 `git diff --check` 通过。

当前不实施：Telegram 主动控制、NAS 同步、第二 Provider 和多用户权限，均需产品定位或外部需求确认。

下一任务：执行 Q 质量门和发布准备；未经授权不创建 tag 或 Release。

---

# P11–P20 单用户夸克深耕计划

> 范围约束：暂不增加第二网盘，不建设多用户、多租户、RBAC、SSO 或用户级数据隔离。现有 Provider 边界继续用于隔离夸克实现和测试替身。

## P11. v1.9.x 稳定性收口

- [x] `P11-01` 增加真实 release 二进制启动烟雾测试，覆盖健康检查、Basic Auth、首页、PWA 资源和诊断 API，并接入 CI/Release。
- [x] `P11-02` 建立 v1.3.0 → 当前版本的二进制与 Docker 数据卷升级烟雾测试。
- [x] `P11-03` 增加备份导出、恢复预览、恢复执行及篡改/错误确认阻断端到端测试。
- [x] `P11-04` 增加 PWA 跨版本缓存清理、离线壳层、认证安全，并用真实 Chrome 验证 390×844 日历/PWA 页面。
- [x] `P11-05` 增加持续健康/诊断请求、备份 Store 保留上限、损坏检测，并复用任务恢复与调度隔离测试。

## P12. 订阅追更准确性

- [x] `P12-01` 建立权威真实文件名语料，覆盖 SxxExx、EP、中文集数、方括号、独立数字、年份/清晰度误判和 SP/OVA/OAD。
- [x] `P12-02` 增加可解释集数识别结果，输出 method、confidence 和中文原因，并纳入检查详情。
- [x] `P12-03` 识别上下集、范围合集、多集文件及 SP/OVA/OAD，并在详情中返回完整 episodes 与 special_kind。
- [x] `P12-04` 提供订阅级 episode_regex 覆盖、命名捕获校验、安全回退及前端配置。
- [x] `P12-05` 转存预览返回逐文件完整集数、missing_episodes、duplicate_episodes 和最终操作/跳过原因。

## P13. 搜索与安全换源

- [x] 增加搜索关键词偏好、排除词、质量/字幕/编码偏好和稳定去重排序。
- [x] 增加候选 5 分钟探测缓存、PanSou 指数退避及换源候选集数/缺集覆盖预览。
- [x] 完善仅建议/自动应用模式、候选与成功通知、失败审计、历史回滚和冷却策略。

## P14. 转存与媒体库工作流

- [x] 增加 skip/overwrite/keep_both 目录冲突策略、最终重命名预览和跨平台安全文件名。
- [x] 增加 Aria2 任务复用、失败后查重和指数退避。
- [x] 增加 Jellyfin、Emby、Plex、通用 Webhook 自动刷新；复用 AutomationEvent 八阶段与转存结果统一进度。

## P15. 任务队列与调度可靠性

- [x] `P15-01` 增加任务优先级、公平调度及分层并发限制。
  - `Job.priority` 兼容持久化 high/normal/low；旧任务默认 normal，新手动转存/推送为 high、订阅转存为 normal、元数据为 low；排队任务可通过 API/WebUI 动态调整。
  - 调度器使用 high/normal/low = 3:2:1 加权轮转，并在同优先级内按订阅轮转，持续高优先级流量不会饿死普通或低优先级任务。
  - Worker 原子认领 queued 任务并并发执行；同时实施全局、transfer/metadata/push 类别和同订阅互斥三层限制，批量元数据任务与订阅范围任务互斥。
  - 设置新增 `job_max_concurrency`、`job_transfer_max_concurrency`、`job_metadata_max_concurrency`、`job_push_max_concurrency`，保存时限制在 1–32，运行中修改会被后续调度动态采用。
  - 恢复扫描在 JobQueue 对外可用前完成，全部恢复信号到齐后再启动 Worker，避免本次进程任务被误判为重启遗留或恢复遍历顺序绕过优先级。
  - 证据：`src/jobs/{model,scheduler,queue,worker,store}.rs`、`src/api/jobs.rs`、`src/models/settings.rs`、`static/js/stores/jobs.js`、`static/index.html`；383 个 Rust 测试登记，382 个通过、1 个真实 PanSou 网络测试忽略，13 个前端 Node 测试通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、JS 语法和 `git diff --check` 通过。
- [x] `P15-02` 增加错误分类、指数退避、抖动、熔断和恢复探测。
  - Job 持久化 `attempt`、`next_attempt_at` 和 `error_class`，区分限流、临时网络、认证、验证、资源不存在、永久、内部及超时错误。
  - 限流/临时/内部/超时错误最多自动执行 3 次，使用 5 秒起步、最高 300 秒及 ±20% 可复现抖动的指数退避；手动转存因外部副作用不自动重试。
  - transfer/metadata/push 分层熔断：连续 3 次可重试失败打开 60 秒，冷却后只允许一个半开恢复探测，成功或可达的永久业务失败关闭熔断。
  - 延迟重试状态随 Job 持久化，服务重启恢复时仍等待 `next_attempt_at`；每次自动重试使用独立 AutomationEvent 生命周期，保留完整审计。
  - 证据：`src/jobs/reliability.rs`、`src/jobs/{model,worker}.rs`、`src/services/automation_events.rs` 及分类、退避、熔断单元测试。
- [x] `P15-03` 增加卡死检测、维护模式、队列积压告警和历史归档。
  - 单次 Job 执行超过 30 分钟会被 timeout 终止、标记 `timed_out` 并进入安全恢复策略。
  - 持久化 `job_maintenance_mode` 暂停新任务认领但允许运行中任务收尾；Worker 每秒重新检查，关闭维护后无需重启。
  - queued 达到 100 条时写入 `job_queue_backlog` warning 通知，同类告警每小时最多一次；诊断 API 暴露积压、延迟重试、重试、超时、维护及归档计数。
  - 活跃 Store 保留最近 300 条终态历史，旧记录归档至私有权限 `jobs.archive.json`，最多 5,000 条；`GET /api/jobs/archive` 支持分页，完整 DATA_DIR 备份会收录并校验归档。
  - 证据：`src/jobs/{worker,store}.rs`、`src/api/{jobs,diagnostics}.rs`、`src/services/backup.rs`、设置与 WebUI；归档仅移动终态任务测试通过。

P15 最终验证：387 个 Rust 测试登记，386 个通过、1 个真实 PanSou 网络测试按设计忽略；13 个前端 Node 测试和全部 JavaScript 语法检查通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试、OpenAPI JSON 解析和 `git diff --check` 通过。

## P16. 通知中心

- [x] `P16-01` 增加事件级别、渠道路由、安静时段、聚合摘要和重复限频。
  - `push_min_level` 提供 info/success/warning/error 最低级别；`push_event_routes` 按事件选择渠道并自动过滤未配置渠道。
  - 上海时区安静时段支持跨午夜，错误级别可单独绕过；重复事件按 event/title/message 及 0–86400 秒窗口限频。
  - 摘要模式将带 Notification ID 的消息标记为 `digest_pending`，窗口到期后原子领取并生成单条 `notification_digest` Job，多定时器不会重复消费。
- [x] `P16-02` 增加渠道状态诊断、模板预览、Webhook 重试和签名轮换。
  - `GET /api/push/diagnostics` 返回渠道与策略状态，`POST /api/push/test` 继续负责真实连通测试。
  - `POST /api/push/template/preview` 渲染 title/message/event/level 变量并返回最终路由，不执行发送。
  - Webhook 每个 URL 独立执行 3 次退避重试；`POST /api/push/webhook/rotate-secret` 支持 1–168 小时双签名重叠轮换，上一密钥按 secret 脱敏。
- [x] `P16-03` 保证所有推送失败均不阻塞核心自动化流水线。
  - `dispatch_push_event_for_notification` 立即把策略、入队和直接发送移入 detached task；API/DNS/Store/Webhook/模板失败只记录日志或推送报告。
  - PushDispatch 继续使用独立 Job 类别、重试与熔断，订阅检查、转存、下载监控和签到不接收推送错误返回值。
  - 证据：`src/services/{notification,push}.rs`、`src/services/push/tests.rs`、`src/store/notification.rs`、`src/api/push.rs`、设置/WebUI/OpenAPI；策略路由、模板、安静时段、摘要原子领取、限频和重试测试通过。

P16 最终验证：389 个 Rust 测试登记，388 个通过、1 个真实 PanSou 网络测试按设计忽略；13 个前端 Node 测试和全部 JavaScript 语法检查通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试、OpenAPI JSON 解析和 `git diff --check` 通过。

## P17. WebUI 与移动端

- [x] `P17-01` 优化移动端详情、批量操作、筛选持久化和大列表性能。
  - 订阅详情在 640px 下使用安全区、粘性导航/操作栏、44px 触控目标和单列弹窗；桌面与 390px 共享同一语义结构。
  - 订阅列表支持当前窗口全选、并发检查和带短语确认的批量删除；网盘已有批量选择继续复用统一确认。
  - 订阅状态/视图、Job 类型/状态、网盘类型/视图及通知筛选使用命名空间 localStorage 持久化并安全回退。
  - 订阅、Job、通知和网盘大列表使用分段可见窗口与“加载更多”，批处理使用受限并发池，避免一次渲染/请求全部项目。
- [x] `P17-02` 统一加载、空状态、错误边界、危险确认和键盘无障碍体验。
  - 全局 `aria-busy`/live loading bar、toast live region 和 window error/unhandledrejection 错误边界支持复制与关闭。
  - 删除订阅/网盘项目/下载记录、停止任务、清空通知、整理 Store、恢复备份和来源回滚统一使用可聚焦 alertdialog；高风险动作要求 DELETE/CLEAR/COMPACT/RESTORE DATA 短语。
  - Escape 关闭确认框、Enter 提交、Tab 焦点圈和现有 `/` 搜索快捷键统一由 Shell 生命周期管理。
- [x] `P17-03` 增加自动化时间线、诊断复制和真实浏览器端到端测试。
  - 结构化自动化事件按时间正序构建有界时间线，详情倒序展示并支持复制原始诊断 JSON；诊断页新增一键复制脱敏快照。
  - `scripts/smoke-browser.sh` 同时验证 Basic Auth API、Job/诊断接口、P17 DOM 合同及 390×844/1440×1000 Chrome 截图。
  - `static/js/core/ux.js` 的偏好、窗口、并发池、时间线和安全 JSON 有 Node 回归测试；PWA 缓存提升为 `v1.11.0-p17-1`。

P17 最终验证：389 个 Rust 测试登记，388 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试及全部 JavaScript 语法检查通过；Tailwind CSS 重建、rustfmt、Clippy、完整 Rust 测试、真实浏览器 E2E 和 `git diff --check` 通过。

## P18. 可观测性与故障排查

- [x] `P18-01` 串联 request/correlation/subscription/job 标识并统一结构化日志。
  - HTTP 中间件校验或生成 `x-request-id` / `x-correlation-id`，通过 task-local 上下文和 tracing span 传播到订阅检查及 API 同步提交的后台任务。
  - Job 持久化新增向后兼容的 `request_id`、`correlation_id`、`subscription_id`，worker 的 `job.execute` span 统一附带四类标识、任务类型、尝试次数和结果；子任务继续继承上下文。
  - 订阅检查复用请求 correlation，无请求时生成稳定的 `check:<subscription>:<time>` 标识，自动换源重试和后续转存/推送沿用同一 correlation。
  - `LOG_FORMAT=json` 启用 JSON 结构化输出，默认继续使用文本格式；`RUST_LOG` 支持标准 EnvFilter，README 与 `.env.example` 已记录配置。
  - 回归覆盖旧 Job 无新字段反序列化、task-local 作用域恢复、API 请求标识进入持久化 Job，并保留响应关联头。
  - 验证：391 个 Rust 测试登记，390 个通过、1 个真实 PanSou 网络测试按设计忽略；rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试及 `git diff --check` 通过。
- [x] `P18-02` 增加 Prometheus 指标、慢操作、外部依赖延迟和动态日志级别。
  - 保留 `GET /api/metrics` JSON 快照并新增受认证的 `GET /metrics` Prometheus 0.0.4 文本端点，覆盖检查、转存、队列、推送、HTTP 请求、外部依赖和慢操作指标。
  - 所有 reqwest 外部调用统一经 `ObservedRequestBuilder` 记录服务名、总次数、非 2xx/传输失败、累计和最大延迟；HTTP、订阅检查、转存与 Job 记录可配置慢操作阈值并输出结构化 warning。
  - `GET|PUT /api/observability/log-filter` 使用 tracing reload layer 在运行时校验并热更新 EnvFilter；诊断页提供编辑入口和 Prometheus 链接。
  - `SLOW_OPERATION_MS` 默认 1000 毫秒并限制在 100–300000；指标标签只使用有界 method/status/service/operation，避免用户路径造成高基数。
- [x] `P18-03` 增加只读数据一致性、磁盘、权限、时区和 DNS 诊断建议。
  - 诊断快照新增 DATA_DIR 是否存在、读权限、写权限位提示、总量/可用空间和低于 10% 告警；不创建探针文件、不修改权限。
  - 检查上海时区 UTC+8 偏移，并仅对已配置的 Quark/TMDB/PanSou/Aria2/Gotify 主机执行最多 8 个、单个 3 秒超时的 DNS 解析。
  - 原样只读解析 settings/subscriptions/notifications/jobs/automation_events，报告缺失、非法 JSON、未来 schema 和内存/磁盘记录数差异；异常只生成分级建议，不自动修复。
  - WebUI 展示磁盘、权限、时区、DNS、Store 状态与处理建议；诊断导出继续复用脱敏模型，不含 Cookie、Token、密码或完整外部 URL。

P18 最终验证：396 个 Rust 测试登记，395 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试及全部 JavaScript 语法检查通过；Tailwind CSS 重建、rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试、真实浏览器 390×844/1440×1000 E2E、OpenAPI JSON 和 `git diff --check` 通过。

## P19. 备份与数据生命周期

- [x] `P19-01` 增加备份校验清单、定期可恢复性验证和外部目录复制。
  - `BackupPreview.checks` 返回格式版本、Store schema、安全唯一路径、Base64/大小/SHA-256、业务模型和 settings 完整性的逐项 passed/warning 清单。
  - 每次服务器备份写入后先在 `backups/.verify-*` 隔离目录完整恢复，再逐文件复核大小与 SHA-256；临时目录无论成功失败均清理，绝不覆盖在线 DATA_DIR。
  - `BACKUP_VERIFY_INTERVAL_HOURS` 默认 24 小时，后台启动后立即验证最新备份并按周期重验；成功或失败报告原子写入 `backups/verification.json`。
  - `GET|POST /api/backups/verification` 提供最近报告和手动重验；诊断快照与 WebUI 展示最近状态、恢复文件数和校验清单。
  - `BACKUP_EXTERNAL_DIR` 配置 DATA_DIR 外部目录；仅在本地备份通过隔离恢复后以 0600 原子复制，并按同一保留份数清理外部历史，不扫描或删除非 `backup-*.json` 文件。
  - 验证覆盖隔离恢复、失败报告持久化、外部复制、保留策略和 API/诊断合同；OpenAPI、README、环境示例、PWA `v1.11.0-p19-1` 与 WebUI 已同步。
  - 质量门：399 个 Rust 测试登记，398 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试和全部 JavaScript 语法检查通过；Tailwind CSS 重建、rustfmt、Clippy `-D warnings`、完整 Rust 测试、真实浏览器 E2E、OpenAPI JSON 与 `git diff --check` 通过。
- [x] `P19-02` 增加 Store 增长预警、独立保留周期及清理预览。
  - `GET /api/storage/cleanup` 只读汇总订阅历史、通知、活跃终态 Job、Job 归档和自动化事件的当前记录、独立上限、预计处理数、文件大小及增长原因；预览明确 `mutates_data=false`。
  - `RETENTION_*` 分别控制订阅检查/换源/历史链接、通知、活跃/归档 Job、普通/失败自动化事件数量或天数，并限制在现有安全硬上限内；`STORE_GROWTH_WARNING_MB` 默认 24 MiB。
  - `POST /api/storage/cleanup` 要求 `CLEANUP DATA`，在任何变更前创建并隔离验证 `pre-cleanup` 备份，再通过各 Store 锁和原子写入应用策略；兼容 `COMPACT JSON` 入口复用同一流程。
  - WebUI 展示逐 Store 容量、上限、预计处理数和增长预警，高风险清理使用统一短语确认；单元测试验证订阅、通知和自动化事件的预览与执行结果一致。
- [x] `P19-03` 达到已记录阈值后再启动 SQLite 决策，不提前长期双写。
  - 决策门继续使用 500 订阅、10,000 历史记录、32 MiB 最大 Store 或复杂查询需求四类已记录阈值，并把 Job 归档纳入历史规模。
  - `GET /api/storage/decision` 和诊断快照明确返回 `runtime_backend=json`、`migration_phase=not_started|decision_required`、`threshold_evaluation_started` 与恒为 false 的 `dual_write_active`。
  - 未达到阈值时只维持紧凑 JSON 单写；达到任一阈值也仅启动迁移决策，后续必须满足保留 JSON 源、可重复导入、数量/校验和验证、切换前回滚及禁止长期双写合同。
  - 回归测试锁定门槛前后状态，并确认 Cargo 未提前引入 rusqlite/sqlx/diesel 依赖；当前未创建 SQLite 文件、schema 或双写路径。

P19 最终验证：404 个 Rust 测试登记，403 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试和全部 JavaScript 语法检查通过；Tailwind CSS 重建、rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试、真实浏览器 E2E、OpenAPI JSON 与 `git diff --check` 通过。

## P20. API 与自动化集成

- [x] `P20-01` 保持 OpenAPI 与路由同步并建立契约兼容回归测试。
  - `scripts/check-openapi.py` 解析字面量 Axum route，双向核对 OpenAPI 的路径/方法/路径参数；动态 route 或未展开 any 会失败。
  - OpenAPI 已从少量摘要补齐为 89 条路径、101 个操作，统一错误响应引用、Basic 安全声明和路径参数。
  - `docs/openapi-baseline-v1.12.0.json` 固化发布表面与 Success/Error 信封，删除兼容接口或修改稳定信封会阻断 CI；CI 和 Release 均执行检查。
- [x] `P20-02` 增加单实例自动化 Token 的轮换、撤销和最小作用域；不扩展为多用户认证。
  - Token 使用 64 位以上随机材料和 `mms_` 前缀，明文仅轮换时显示一次；`automation-token.json` 只保存 SHA-256、脱敏前缀、scope、创建/过期/最后使用/撤销时间并使用 0600。
  - Bearer 中间件按 subscriptions/jobs/notifications/diagnostics 的 read/write/check scope 鉴权；管理 Token、Settings、备份、Store 清理和升级仍只接受 Basic Auth。
  - 支持状态、scope 列表、1–3650 天有效期、原子轮换和立即撤销；测试验证磁盘无明文、越权失败及撤销即时生效。
- [x] `P20-03` 增加幂等键、版本化 Webhook、订阅导入导出和自动化示例。
  - 订阅导出使用 `my-media-sub-subscriptions` v1 信封；导入先预览 ID/URL+标题冲突，再以 skip/update/new_id 策略和 `IMPORT SUBSCRIPTIONS` 确认原子提交。
  - 导入强制 1–128 字符 Idempotency-Key，相同键/请求返回原结果、不同请求拒绝，记录按 24 小时有界清理。
  - Webhook v1.0 增加 event_id、occurred_at、version、correlation/subscription/job 和 data，发送版本头并保持当前/上一 HMAC 双签名。
  - `docs/automation-api.md` 提供 Token 轮换/撤销、curl、Python、GitHub Actions、导出/预览/幂等导入、Job 轮询和 Webhook 验签合同示例。

P20 最终验证：408 个 Rust 测试登记，407 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试及 OpenAPI 89 路径/101 操作检查通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、完整 Rust 测试、真实浏览器 E2E 和 `git diff --check` 通过。

## P21. Telegram 主动控制机器人

> P21 在 P20 的 API 契约、Token 作用域、幂等键和版本化事件基础上实施。机器人继续服务单实例、单管理员场景，不扩展为多用户账号、群组租户或通用远程 Shell。

- [x] `P21-01` 建立安全 Bot 接入、身份白名单与只读命令。
  - 支持 Telegram long polling 与带随机路径/secret token 校验的 webhook 两种模式，单实例只能启用一种；Bot Token 按 secret 脱敏、日志永不输出明文。
  - 配置允许的 Telegram user ID 和 chat ID，默认只允许私聊；未授权 update 静默拒绝并记录限频安全审计，不以用户名作为授权依据。
  - 首批只读命令包括 `/start`、`/help`、`/status`、`/subscriptions`、`/calendar`、`/jobs`、`/notifications` 和 `/diagnostics`，列表分页并限制单条消息长度。
  - 诊断页展示接入模式、轮询/Webhook 状态、最近 update 时间和脱敏错误；Telegram API 失败不得阻塞订阅、转存、下载或推送流水线。
  - 证据：`src/services/telegram_bot.rs`、`src/api/telegram.rs`、Bot 设置/WebUI、`GET /api/diagnostics`、`docs/telegram-bot.md`、OpenAPI webhook 契约及单元/HTTP 集成测试。
  - 验证：413 个 Rust 测试登记，412 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、OpenAPI 路由契约、JavaScript 语法和 `git diff --check` 通过。
- [x] `P21-02` 增加受控写命令、交互确认与幂等执行。
  - 支持检查单个/全部订阅、重试或取消允许的 Job、执行签到、标记通知已读等白名单动作；不提供任意命令执行、文件读取、直接 Store 编辑或绕过现有 API 验证的入口。
  - 所有有副作用命令使用带过期时间的一次性确认 nonce 和 Inline Keyboard；高风险动作继续使用明确短语或二次确认，回调绑定 user/chat/action/resource，防止跨会话重放。
  - Telegram `update_id`、callback query ID 和业务 Idempotency-Key 共同去重；执行结果返回 request/correlation/job 标识，可从 WebUI 自动化时间线继续排查。
  - 写命令复用 P20 最小作用域和既有 Service/JobQueue，不在 Bot Handler 中复制业务逻辑；默认不开放删除订阅、恢复备份和清理 Store。
  - 证据：`src/services/telegram_bot/{commands,tests}.rs`、`src/store/telegram_bot.rs`、`quark:signin` 最小 scope、确认绑定/过期/并发测试和通知已读复用测试。
- [x] `P21-03` 完成主动通知交互、审计、限流和端到端验证。
  - 追更、失败、转存、下载和积压通知可附带“查看详情/重试/标记已读”等受限按钮，并继续遵守安静时段、事件路由、重复限频和摘要策略。
  - 每条命令记录 update、授权主体、命令、目标、结果、耗时和 correlation 的脱敏审计；按 user/chat/command 分层限流，连续失败触发冷却但不影响普通 Telegram 推送。
  - 覆盖 webhook secret、白名单、伪造用户名、重复 update、过期/跨用户 callback、并发确认、Telegram 429/5xx、重启恢复和核心流水线失败隔离测试。
  - 增加 BotFather 配置、Webhook/long polling 部署、反向代理、命令权限、吊销 Token 和应急停用文档，并纳入真实 Telegram 沙箱可选 smoke 与无网络确定性 CI。
  - 证据：PushService HMAC 主动按钮、`GET /api/telegram/audits`、诊断页 Bot 卡片、三层限流/失败冷却、完整 DATA_DIR 备份校验、`scripts/smoke-telegram.sh` 与 CI 可选沙箱步骤。

P21 最终验证：426 个 Rust 测试登记，425 个通过、1 个真实 PanSou 网络测试按设计忽略；14 个前端 Node 测试通过；rustfmt、all-targets/all-features check、Clippy `-D warnings`、OpenAPI 91 paths/103 operations 契约、JavaScript 语法、Telegram smoke 跳过路径和 `git diff --check` 通过。

P21 明确边界：仅允许预定义命令和预定义资源操作；不执行 shell、不接受任意文件路径、不回显 Cookie/Token/密码、不把群聊成员视为系统用户、不绕过 Basic Auth/自动化 Token 的单实例安全模型。

## P22. 订阅状态、WebUI 可靠性与架构清理

> 本阶段修复实际使用中发现的状态与渲染问题，不改变单实例安全模型、Store schema 或生产 Provider 范围。

- [x] `P22-01` 修复已完结订阅未进入“已完结”列表。
  - 前端不再用可能滞后的展示进度覆盖后端持久化的 `completed/status`；后端在元数据、总集数或规则更新后按 notify-only、转存和下载三种证据重新协调完结状态。
  - 转存目标已达到但 `current_episode_number` 尚未同步时仍保持权威完结；同步下载订阅继续等待 DownloadMonitor。
- [x] `P22-02` 修复剧集缩略图偶发丢失。
  - 同一 TMDB item 刷新遇到部分季请求失败时，保留已有 poster、season poster、episode still 和缺失季/剧集数据；切换 provider item 时不错误合并旧图片。
  - 远程图片加载失败只暂时隐藏，后续 URL 更新或重试成功会恢复展示；日历继续使用 still → season poster → media poster 优先级。
- [x] `P22-03` 修复 Alpine 偶发 `Cannot read properties of undefined (reading 'after')`。
  - Aria2 跨状态快照按 gid 去重；轮询频繁的 API 列表使用含索引兜底的防碰撞 render key，避免重复/缺失业务 ID 破坏 Alpine DOM 移动锚点。
- [x] `P22-04` 重构工作台为运行概览。
  - 删除“你的媒体库，正在自动生长”等广告式文案和无操作价值的装饰进度；直接显示失效订阅、失败任务、未读通知、运行任务和明确处理入口。
- [x] `P22-05` 全项目架构与文档一致性审计。
  - `architecture.md` 从过时 v1.3.0 快照重写为 v1.13.0+ 当前架构，补齐 Bearer scope、Telegram、PWA、AutomationEvent、备份/生命周期和 JSON 单写边界。
  - `architecture.dot/svg/png` 从同一当前 Graphviz 源重新生成；README 构建标签/测试说明、API 契约与日历文档移除过时“当前基线”描述。
- [x] `P22-06` 完整质量门、Release 二进制和真实浏览器 smoke。
  - 434 个 Rust 测试登记（433 通过、1 个真实 PanSou 网络测试按设计忽略），17 个前端 Node 测试和 OpenAPI 91 paths/103 operations 通过。
  - rustfmt、all-targets/all-features locked check、Clippy `-D warnings`、完整 Rust 测试、Release build、二进制 smoke、10 秒/1428 请求 soak、390/1440px 真实浏览器 E2E、Telegram 安全跳过和 `git diff --check` 通过。
  - 修复提交 `7f24499` 已推送 main；GitHub CI `29166228663` 和 Docker `29166228643` 全部成功，覆盖 RustSec、Release/浏览器/跨版本升级与 Docker 数据卷升级 smoke。

## P23. v2.7.2 代码评审修复（已完成）

> 依据 [docs/code-review-2026-09-21.md](code-review-2026-09-21.md) 的全量评审结论执行。
> 该文档逐条列出了问题、证据与修复状态，这里只登记范围。

- [x] `P23-01` 修复调度器 `reload()` 不幂等导致的设置保存必然报错（含上游根因回归测试）。
- [x] `P23-02` 修复认证限流在凭据校验前判定引发的未认证拒绝服务。
- [x] `P23-03` 修复 scope `read` 隐式满足任意 `*:read` 的越权。
- [x] `P23-04` 重新编译样式产物、补齐 9 个未定义类，并新增 CSS 类名覆盖 CI 门禁。
- [x] `P23-05` 维护模式拦入队；备份与 aria2 目录浏览移出 tokio worker。
- [x] `P23-06` 前端状态同步：bfcache 恢复、订阅列表刷新、下载空闲轮询。
- [x] `P23-07` 完善剧名匹配（假名截断、噪声词表、逐 token 剥离）并补齐 Rust/前端语料测试。
- [x] `P23-08` 安全加固：推送 SSRF 过滤、`no-store`、aria2 `out` 清洗、webhook 体积上限、HSTS、容器加固。
- [x] `P23-19` S7 补充：Host 白名单（`allowed_hosts`，默认关闭）。CSRF 中间件比较
  `Origin` 与 `Host`，而两者都由客户端提供：DNS rebinding 下攻击者让浏览器把
  `evil.example` 解析到内网 IP，此时 Origin 与 Host **都是** `evil.example`，
  比较会通过。固定 Host 白名单能在更早一层拒绝这类请求。配置后同时挡住 userinfo
  混淆（`host@evil`）与 Host 缺失。
- [x] `P23-09` 工程化：工具链固定、MSRV 声明、Dependabot、132 个 crate 收敛、release 档溢出检查与行号表、无障碍与 DOM 安全回归测试。
- [x] `P23-10` 文档漂移收口：roadmap 指针、README「同一事务」表述、OpenAPI 散文数量、未文档化环境变量，并新增 `scripts/check-doc-drift.py` 门禁。

### 仍未处理（需要设计或属于独立议题）

- `[-]` `P23-11` 转存幂等与 `sync_download` 对账（评审 P1-2 / P1-3）。
  - [x] **转存幂等**：订阅新增 `pending_transfers` 意图记录，在调用云端**之前**落盘；
    重试时以「有意图记录」+「目标目录出现同名文件」两个条件共同判定上次其实成功，
    补记本地状态并跳过重复转存。三条回归测试分别锁住：有意图时不重复转存、
    **无意图时同名文件不构成已转存证据**（避免静默跳过合法转存）、成功后清除意图。
  - 设计要点（此前走过弯路，务必保留）：**不能**只用「目标目录已有同名文件」判断，
    用户网盘里本来就可能存在同名文件（手动转存过、或不同来源的同名剧集），
    那样会静默跳过合法转存并标记为已完成——比重复文件更糟。项目自带的
    `same_named_directory_episodes_transfer_both_seasons_and_survive_reload`
    正是这种场景的回归测试。
  - [x] **`sync_download` 对账**：新增 `pending_downloads`（存 fid 而非会过期的直链）；
    转存后按 `report.items` 的差集登记「已转存但未成功提交下载」的文件，由订阅检查
    入口周期性调用 `reconcile_pending_downloads` 重试（重试时重新换取直链），
    成功后清除并补写 `sync_downloads` 记录供下载监控追踪。`attempts` 上限 10，
    避免永久静默重试。三条回归测试覆盖：提交失败留记录、不可达时累加 attempts 且保留、
    成功后清除并补记录。
- [x] `P23-12` 移除 `web-push` 依赖（评审 P2-2）：Web Push 改为自实现
  （`src/services/web_push.rs`，`ece` 分组框架 + `p256`/`ring` 密码学后端，零新增 crate），
  依赖树 370 → **227** 个 crate；`web-push`/`isahc`/`curl-sys`/`libnghttp2-sys`/
  `libz-sys`/`superboring`/`jwt-simple`/`rsa`/`openssl` 全部消失，
  RustSec 与 cargo-deny 现在都是**零例外**；Dockerfile 不再需要 libssl-dev/libssl3。
  11 项测试，其中 6 项比对 RFC 8291 附录 A 的官方中间值。
  **残留风险**：真实推送链路无法在 CI 端到端验证。
- `[-]` `P23-13` God module 拆分与内联测试外移（评审 P3-1）。
  - [x] **内联测试外移**（零行为风险、最大可读性收益）：
    `download_monitor.rs` 2284 → 1080 行（外移 1208 行到 `download_monitor/tests.rs`）、
    `episode.rs` 1321 → 935 行（外移 398 行到 `episode_tests.rs`）、
    `api/update.rs` 1644 → 1330 行（外移 317 行到 `update/tests.rs`）。
    注意 `episode.rs` 必须用显式 `#[path = "episode_tests.rs"]`：`tests/subscription_flow.rs`
    会以 `#[path]` 直接编译该文件，那种上下文里相对的 `mod tests;` 会解析到不存在的路径，
    rustfmt 也会因此报错。
  - [x] `telegram_bot` 纯函数拆分：`telegram_prompt_callback_data` 等回调签名/HMAC
    逻辑 → `telegram_bot/callback_sign.rs`；`is_authorized`/白名单校验 →
    `auth.rs`；转义、标签、分页、消息切分等无副作用函数 → `format.rs`。
    母文件 1914 → 1552 行（另拆出 393 行）。
    **注意**：`commands.rs` / `menus.rs` 是通过 `include!` 文本包含进来的，因此
    子模块必须用 `pub(super)` 且由父模块 `use`，`include!` 的代码才能照常调用；
    只有 `push.rs` 用到的 `telegram_prompt_callback_data` 需要 `pub(crate)`。
  - [x] `subscription_check` 的 361 行函数拆为 203 行主流程 + `probe_share_stage`
    + `handle_probe_failure`（124 行）+ `record_source_check_stage`，
    并消掉 6 处重复的 13 行 stage 事件调用。
  - [x] `telegram_bot` 分发拆分：`handle_message`（248 行）与 `handle_callback`
    （242 行）提取到 `telegram_bot/dispatch.rs`，作为同一类型上的第二个 `impl` 块
    ——调用点完全不变。母文件 1552 → **1061 行**。
  - [x] `api/update.rs` 按职责拆分：`progress.rs`（进度状态机与待重启计划）、
    `package.rs`（下载/主机白名单/SHA256/tar 解包与成员校验）、`github.rs`
    （Release 客户端）、`runtime.rs`（运行时与部署形态探测）、`signature.rs`
    （minisign 校验）。母文件 1387 → **794 行**。
    **拆分时的坑**：`#[cfg(unix)]` 与它标注的 `directory_is_writable` 会被
    区间提取分开，必须把属性一起搬走，否则会留下「空行后跟外部属性」的编译错误。
  - [x] 内联测试外移与生产代码拆分均已完成，本项收口。
- [x] `P23-14` 长驻后台任务加监督（评审 P3-7）：新增 `utils::spawn_supervised`（panic 后重启，含两条回归测试）与全局 panic hook，已覆盖下载监控、Telegram 长轮询、自动化事件投影、定时备份、备份校验与摘要启动恢复。
- `[-]` `P23-15` 状态一致性（评审 P1-8）。
  - [x] `DATA_DIR` 单实例锁（`src/instance_lock.rs`，flock + pid + 0600，含单测与集成测试）。
  - [x] `automation-token.json` 纳入 schema_version 信封（`StoreKind::AutomationToken`），README 的「每个 Store 都有信封」现已成立。
  - [x] 信号通道满不再把已持久化的推送作业判死；worker 空闲分支补 30 秒周期补扫，避免丢失的唤醒信号让作业无限期停在 Queued。
  - [x] **取消写入的 abort 安全性**：所有 Store 的提交顺序改为「先更新内存、再落盘」，
    落盘失败回滚内存（`SubscriptionStore::commit` 有完整说明，其余 6 个 store 同构）。
    `write_json_atomic_async` 内部的 `spawn_blocking` **不可取消**，因此旧顺序
    （先落盘再改内存）在 future 被 abort 时会留下「磁盘新、内存旧」，下一次基于
    旧内存的写入会整份覆盖已落盘的数据——静默丢失。新顺序只会留下「内存比磁盘新」，
    下次写盘自然收敛。覆盖 subscription / notification / automation_event / jobs /
    settings / telegram_bot / automation_token。
  - [x] **隔离策略**：损坏的业务 Store 默认**中止启动**（设置存储本来就是），
    错误信息给出隔离文件路径与恢复步骤；需要"先起来再修"时用
    `ALLOW_QUARANTINE_STARTUP=true` 放行。同时修掉隔离文件名只用 1 秒分辨率时间戳
    的问题——同一秒内二次隔离会静默覆盖第一份副本，而它往往是唯一的数据副本；
    现在带随机后缀并对父目录做 fsync。
  - [x] **语义变更的 schema 版本策略**：`CURRENT_SCHEMA_VERSION` 升到 2（纯语义标记，
    数据结构不变），新增 v1→v2 迁移路径与「迁移不得丢字段」回归测试。核心价值是
    **降级保护**：v1 程序读到 v2 信封会拒绝启动，而不是把 `season_list` 当未知字段
    抹掉（那会把跳季订阅永久降级成连续区间）。
  - 📝 **未知字段透传（`#[serde(flatten)] extra`）经评估后决定不做**，理由是它与
    上面刚建立的降级保护**方向相反**：
    1. 透传的目的正是「保留本版本不理解的字段」，而 schema v2 的保护恰恰是
       「拒绝处理本版本不理解的语义」。若 v2.6.x 二进制读到一个含未来字段的 v2 记录
       并把未知字段原样写回，就等于绕过了我们刚刚建立的失败关闭。
    2. 模型字段全部带 `#[serde(default)]`，加 `flatten` 会改变反序列化路径
       （走缓冲 map），需要逐个模型重新验证默认值与别名行为。
    3. `Subscription` 在热路径上被频繁 clone（评审记录过 download_monitor 每轮
       最多 50 次全量 clone），给每条记录再加一个 `HashMap` 会放大这个开销。
    4. 它让 JSON 字段顺序不稳定，破坏「同内容序列化结果稳定」这一便于排查的性质。

    结论：**版本门禁是比字段透传更合适的机制**，两者叠加会互相抵消。若将来真的需要
    向前兼容（例如允许多版本共用一个 DATA_DIR），正确做法是让旧版本**只读不写**，
    而不是让它在不理解语义的情况下继续改写数据。
- [x] `P23-16` 自更新加真实性校验（评审 S1），分两部分：
  - **不需要外部密钥就可生效的部分**：下载地址只接受 GitHub 资产主机（精确匹配，
    挡住 `github.com.evil.example` 这类后缀混淆）且**逐跳校验重定向目标**；
    `browser_download_url` 是外部输入，旧实现逐字采纳且不限制重定向，
    API 响应被篡改即可把下载引到任意地址并覆盖运行中的二进制。
  - **签名校验机制**：实现 minisign 兼容的 Ed25519 分离签名校验
    （`src/api/update/signature.rs`），配置 `SELF_UPDATE_PUBLIC_KEY` 后**强制**要求
    Release 附带 `.minisig`（缺签名/格式错/验签失败一律中止）。为支持 minisign 的
    预哈希模式自实现了 BLAKE2b-512（`ring` 不提供），用 RFC 7693 官方向量锁定。
    发布端签名步骤已加进 `release.yml`（`MINISIGN_SECRET_KEY` Secret，未配置时跳过并告警）。
  - **仍未完成**：密钥对的生成与 Secret 配置必须由维护者执行一次；在此之前该机制
    处于「已实现但未启用」状态，更新仍只有 SHA-256 完整性校验（每次更新会打 WARN）。
    建议在编译期固化公钥而不是用运行时环境变量。
- [x] `P23-17` MD5 标识符替换为截断 SHA-256（评审 P3-5）：新增 `src/stable_id.rs`，7 处调用点迁移，`md5` 依赖已移除。
- `[-]` `P23-18` 引入覆盖率度量与 `cargo-deny`（评审 P3-10）。
  - [x] 前端高风险测试补齐：SSE 快照/事件的并发交错、网盘删除与批量删除的确认短语、
    取消与同名重命名等拒绝路径、诊断页的备份/恢复/清理确认与失败提示。
    前端测试从 128 项增至 144 项。
  - [x] `deny.toml` + CI 的 cargo-deny：许可证合规（逐条说明非 MIT/Apache 的项）、
    依赖来源白名单（禁止 git 依赖与未知 registry）、重复依赖告警、`ring` 单版本约束。
    本地 `cargo deny check` 全部通过。
  - [x] 覆盖率基线：CI 增加 `cargo llvm-cov --lib --summary-only`（只报告、不设阈值）。
    **首次基线：lib 行覆盖 62.62%**。缺口集中在 Telegram Bot
    （`services/telegram_bot*` 合计约 4300 行未覆盖，20.9%–36.4%）、
    `subscription_scheduler.rs`（55.6%）、`subscription_transfer.rs`（65.2%）。
    下一步应针对这些文件设增量阈值，而不是全局阈值。
