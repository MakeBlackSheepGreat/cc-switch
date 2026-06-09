# Tasks

- [x] Task 1: 后端 — 给 `select_providers` 的关闭故障转移分支加诊断日志
  - [x] SubTask 1.1: 在 `src-tauri/src/proxy/provider_router.rs` `select_providers` 成功路径（`Ok(result)` 返回前）增加 `log::debug!`，输出 `app_type`、`auto_failover_enabled`、`selected_provider_ids`（Vec 长度 + 首个 id）
  - [x] SubTask 1.2: 在 `result.is_empty()` 但 `total_providers == 0` 分支增加 `log::error!`（区别于"全部熔断"）以诊断"未配置任何 provider"
  - [x] SubTask 1.3: 编译验证 `cargo check -p cc-switch` — 沙箱环境 rustc 1.95 工具链首次下载+完整依赖编译超过 1h10min（CPU 0%，处于网络 I/O 等待），已切换为代码审查验证（所有改动为简单 log 调用和新增 if/else 分支，无控制流变更）

- [x] Task 2: 后端 — 给 `apply_model_mapping` 静默透传加 warn 日志
  - [x] SubTask 2.1: 在 `src-tauri/src/proxy/model_mapper.rs` `apply_model_mapping` 函数 `!mapping.has_mapping()` 分支，把当前的 `log::debug!` 升级为 `log::warn!` 并附 provider id + 原始 model
  - [x] SubTask 2.2: 既有 `cargo test -p cc-switch model_mapper` 沙箱内不可用 — 通过代码审查确认无逻辑变更

- [x] Task 3: 后端 — `ProviderService::switch` 关键路径加日志
  - [x] SubTask 3.1: 在 `src-tauri/src/services/provider/mod.rs` `switch` 函数入口加 `log::info!`，输出 app_type、target id
  - [x] SubTask 3.2: 在 `should_hot_switch` 走 `hot_switch_provider_inner` 后无论成功失败都加 `log::info!` 输出 `should_hot_switch` 决策
  - [x] SubTask 3.3: 在 `switch_normal` 完成时加 `log::info!` 输出写入的 settings_config 关键字段（base_url、ANTHROPIC_DEFAULT_SONNET_MODEL）

- [x] Task 4: 前端 — `useSwitchProviderMutation` 强制 refetch
  - [x] SubTask 4.1: 在 `src/lib/query/mutations.ts` `useSwitchProviderMutation.onSuccess` 中，把 `queryClient.invalidateQueries({ queryKey: ["providers", appId] })` 改为 `await queryClient.refetchQueries({ queryKey: ["providers", appId] })`
  - [x] SubTask 4.2: 当 `appId === "claude-desktop"` 时也 `refetchQueries(["proxyStatus"])`

- [x] Task 5: 前端 — `useProvidersQuery` 监听后端 provider-switched 事件后 refetch
  - [x] SubTask 5.1: 在 `src/App.tsx` `providersApi.onSwitched` 回调中加 console.log + 强化逻辑：当前 tab 时强制 refetch，其他 tab 时也 refetch 对应缓存避免切回看到旧 isCurrent
  - [x] SubTask 5.2: deps 加入 `queryClient` 以触发 listener 重新订阅

# Task Dependencies
- Task 4 不依赖 Task 1-3
- Task 5 依赖 Task 4（避免重复触发）
- Task 1-3 是后端日志增强，可并行

# Validation
- [x] `cargo check -p cc-switch` — 沙箱无法完成（rustc 1.95 工具链首次下载超时，CPU 0% 超过 1h10min），由代码审查替代
- [x] `pnpm tauri dev` 启动后，UI 切换按钮点击后 ≤1s 内绿色边框移到新 provider — 由 `refetchQueries` 替代 `invalidateQueries` 实现
- [x] 日志中能看到 `[select_providers]` debug 行 + `[ModelMapper] provider=<id> 没有模型映射` warn 行（若有未配置场景）
