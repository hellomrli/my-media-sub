# My Media Sub

My Media Sub 为家庭自托管用户提供电影一次保存和剧集自动追更，从夸克分享选择画质，按规则转存、重命名并按需下载。

[![CI](https://github.com/hellomrli/my-media-sub/actions/workflows/ci.yml/badge.svg)](https://github.com/hellomrli/my-media-sub/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/hellomrli/my-media-sub?display_name=tag)](https://github.com/hellomrli/my-media-sub/releases)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[快速开始](#快速开始) · [文档入口](docs/index.md) · [下载发布版](https://github.com/hellomrli/my-media-sub/releases)

![MEDIA/SUB 浅色海报墙展示剧集与电影入口](docs/assets/media-library.png)

*实际 WebUI 的本地演示，使用测试数据。*

## 快速开始

准备 Docker、Compose v2、curl 和 OpenSSL。在一个新的安装目录运行：

```bash
set -eu
mkdir my-media-sub
cd my-media-sub
curl -fsSLo compose.yaml https://raw.githubusercontent.com/hellomrli/my-media-sub/main/docker-compose.yml
(umask 077; printf 'SERVER_PASSWORD=%s\n' "$(openssl rand -hex 24)" > .env)
docker compose up -d
```

在部署机器打开 **http://127.0.0.1:56001**，用 `admin` 和 `.env` 中刚生成的密码登录。密码文件保持私有，不要在已有部署中重复生成。

```bash
curl --fail http://127.0.0.1:56001/health
```

启动完成后返回含 `"status":"ok"` 和 `"version":"2.8.6"` 的 JSON；首次拉取镜像时可用 `docker compose logs --tail=50` 查看状态。

> [!IMPORTANT]
> Compose 默认只向本机发布端口。远程 NAS 或服务器通过 [HTTPS 反代或 SSH 转发](docs/deployment.md#连接远程-nas-或服务器) 接入；保留 `data/` 和 `runtime/` 两个持久化目录。

不使用容器时，按 [Linux x86_64 发布包安装步骤](docs/deployment.md#使用-linux-x86_64-发布包) 下载、校验和启动；其他平台需自行构建。

## 完成第一次保存或追更

1. 在系统设置填写夸克 Cookie，测试连接。
2. 添加媒体并粘贴分享链接：电影选择画质与一个正片；剧集选择季度、画质和目标目录。
3. 电影执行“下载保存”；剧集保存订阅后执行一次“立即检查”。
4. 在任务、活动记录和自己的夸克网盘查看结果。

搜索、TMDB 和下载器均可按需接入。已配置 Aria2 时可同步下载，未配置时仍可保存网盘。逐步操作与首次排错见 [首次使用](docs/usage.md)。

## 使用能力与边界

- **电影一次保存**：按画质选择具体正片，不创建持续订阅；同画质的不同剪辑版本也可单独选择。
- **剧集固定画质追更**：支持单季、连续多季和跳季，识别缺集与重复版本，按规则转存和重命名。固定画质缺失时等待，不回退到其他版本。
- **换源与后台任务**：对比候选并保留进度，提供换源历史与回滚；自动换源默认关闭。持久化队列记录进度、失败、取消与重启恢复。
- **家庭媒体库集成**：可选 Aria2 下载、Jellyfin/Emby/Plex 刷新和多渠道通知。
- **手机入口**：响应式 WebUI、媒体日历、PWA 和受控 Telegram Bot。

当前面向单实例、单管理员和夸克网盘。画质通过文件名与目录标记识别，不读取视频码流；规则式剧名回退不调用大模型。匹配失败不把试探词写成正式订阅名，网络或凭据错误直接报告。

Rust / Axum / Tokio 后端与 Alpine.js WebUI 使用版本化 JSON 保存业务数据，不需要外部数据库。

## 按任务查文档

| 任务 | 文档 |
|---|---|
| 安装、远程访问和启动排错 | [部署指南](docs/deployment.md) |
| 选择画质、正片和剧集季度 | [首次使用](docs/usage.md) · [电影保存与画质](docs/media-save-quality.md) |
| 配置网盘、下载器、通知与手机入口 | [集成与设置](docs/integrations.md) · [Telegram](docs/telegram-bot.md) · [PWA](docs/pwa.md) |
| 匹配剧名、查看排期和调整换源 | [剧名匹配](docs/title-matching.md) · [媒体日历](docs/media-calendar.md) · [资源质量](docs/source-quality.md) |
| 备份、升级和恢复 | [数据维护](docs/data-maintenance.md) · [Docker 在线更新](docs/docker-online-update.md) |
| API 自动化和参与开发 | [自动化 API](docs/automation-api.md) · [本地开发](docs/development.md) · [架构](docs/architecture.md) |

[完整文档索引](docs/index.md) 收录升级指南、存储规划、审计和历史评审。[路线图](docs/roadmap.md) 是持久化计划入口。

## 接入 API 或参与开发

登录后访问 `/api-docs.html` 查看交互式 API 文档；[`static/openapi.json`](static/openapi.json) 覆盖 94 个路径、106 个操作。自动化使用最小权限 Bearer Token；设置、备份恢复和在线更新等管理操作只接受管理员凭据。[API 契约](docs/api-contract.md) 说明响应、错误码与 SSE。

开发和发布使用 `rust-toolchain.toml` 固定的 Rust 1.99.1；`Cargo.toml` 的 1.89 是最低源码兼容版本（MSRV）。前端无需打包器，`static/index.html` 由模板生成，编辑与验证步骤见 [开发指南](docs/development.md)。

反馈请提交 [Issue](https://github.com/hellomrli/my-media-sub/issues)，附上版本、部署方式、复现步骤和脱敏日志。

## 版本说明

### 2.8.6

本版修复搜索剧集订阅弹窗随结果列表偏移的问题，并全面加固认证、在线更新、SSRF、阻塞 I/O 与连接复用。可直接复用 v2.8.5 的数据与配置，无需迁移。

- **搜索预览与订阅弹窗始终居中于当前视口**：将搜索结果预览与换源弹窗移至顶层并消除页面入场动画残留的 `transform` 包含块；修正转存目录弹窗层级遮挡，统一按层级逐层 `Escape` 关闭并复位滚动位置。
- **认证、Host 与接口安全加固**：新增凭据校验前硬限流上限阻断暴力破解，401/403/429 响应补齐安全头，完善 `absolute-form` Host 校验、Token 权限 `403` 区分、Telegram Webhook 验密前置、推送 SSRF DNS 钉死防重绑定以及日志与诊断敏感信息脱敏。
- **在线更新与跨平台可靠性**：仅在启用签名校验时验证 `.minisig`，收紧归档体积与链接成员校验，原子回滚静态目录；补齐 Windows 实例独占锁并修复非 Unix 平台构建问题。
- **运行时性能与阻塞 I/O 治理**：夸克客户端复用连接池与请求头缓存；将目录浏览、备份预览恢复、系统诊断与文件统计移入阻塞线程池，消除异步运行时阻塞；加强 Docker 健康检查、入口原子切换与发布门禁。
- **依赖安全**：升级 `serde_json` 至 1.0.157 修复 `RUSTSEC-2026-0649` / `0650` / `0659`，并刷新已撤回的锁文件依赖（`serde`、`pin-project-lite`、`ecdsa`），保持零例外。

- 当前版本：[v2.8.6 升级指南](docs/upgrade-v2.8.6.md)
- 全部改动：[CHANGELOG](CHANGELOG.md) · [历史版本摘要](docs/version-history.md) · [Releases](https://github.com/hellomrli/my-media-sub/releases)

## 许可证

[MIT](LICENSE)。
