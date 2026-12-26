# v2.8.6 升级指南

[文档入口](index.md) · [完整变更](../CHANGELOG.md) · [GitHub Release](https://github.com/hellomrli/my-media-sub/releases/tag/v2.8.6)

v2.8.6 与 v2.8.5 使用相同的 JSON Store schema、备份格式和 API 契约，无需迁移。升级前保留一份已核对的备份，不要删除 `data/`、`runtime/` 或原有 `.env`。

## 部署与核对

Docker Compose 用户在原部署目录运行：

```bash
docker compose pull
docker compose up -d
curl --fail http://127.0.0.1:56001/health
```

固定版本时使用 `ghcr.io/hellomrli/my-media-sub:2.8.6`。确认健康检查返回 `"version":"2.8.6"`，并核对原订阅、设置和待处理任务。WebUI 在线更新只替换程序和静态文件；要同时更新容器基础系统与入口脚本，请拉取最新镜像并重建容器。

独立部署按[发布包安装步骤](deployment.md#使用-linux-x86_64-发布包)下载归档与同名 `.sha256`，校验后停服，同时替换程序和完整 `static/`。本次 Release 未提供 `.minisig`。配置了 `SELF_UPDATE_PUBLIC_KEY` 的客户端会拒绝无签名归档；请使用镜像或按自己的信任策略手动升级，不要关闭强制验签。

## 升级后需要注意什么

- 搜索页面点击“预览 / 订阅”后，弹窗现在位于顶层并始终居于当前视口中央，不再随搜索结果数量向下偏移。升级后若浏览器仍加载旧缓存，可强制刷新或在 PWA 更新提示中选择“立即更新”（静态资源版本 `2.8.6`，缓存代次 `v2.8.6-modal-fix-1`）。
- 认证失败在 60 秒内达到硬上限后将直接返回 `429`，有效自动化 Token 权限不足时返回 `403`（`insufficient_scope`）且不再计入失败限流。
- 若自定义了非法 `SERVER_HOST` 环境变量，服务将直接报错退出而不再静默回退到 `0.0.0.0`；如需监听本机请显式设为 `127.0.0.1` 或 `localhost`。
- 推送通道对非公网/重绑定地址与跨站重定向增加了强制 SSRF 拦截；仅依赖内网测试地址的场景需遵循白名单规范。

## 回滚

停服后换回 `2.8.5` 镜像，或旧二进制及其配套 `static/`。不需要回滚数据库；同一个数据目录不要同时启动新旧实例。
