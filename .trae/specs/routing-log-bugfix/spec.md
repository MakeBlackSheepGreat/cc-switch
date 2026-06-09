# CC Switch 路由切换 Bug 修复 Spec

## Why
用户报告：通过 UI 切换按钮把目标供应商切到 OpenAI 第三方供应商后，代理依然把所有请求路由到 `https://api.xiaomimimo.com/anthropic/v1/messages`（小米 MiMo），导致 mimo 模型被错误地传入 OpenAI 兼容端点。日志显示在 `auto_failover_enabled=false` 期间没有任何 `switch_provider` / `hot_switch_provider` 成功记录，但前端 UI 可能误显示"已切换"。

## What Changes
- 在 `select_providers` 关闭故障转移分支的返回值里加入"实际命中 provider id 与期望不一致"的诊断日志
- 让 `switchProviderMutation.onSuccess` 在切换成功后强制 refetch（而非只 invalidate），并新增事件桥
- 在 `apply_model_mapping` 静默保留原样路径上加入 warn 日志（带 provider id + 原始 model）
- 在 `ProviderService::switch` 的所有早返回路径上加入更明确的日志
- 新增一条关键不变量：故障转移关闭 + 当前 provider 已配置 → 立刻 refetch `useProvidersQuery` 并 emit `provider-switched`

## Impact
- Affected specs: 故障转移路由、模型映射、UI 同步
- Affected code:
  - `src-tauri/src/proxy/provider_router.rs` (select_providers 诊断)
  - `src-tauri/src/proxy/model_mapper.rs` (warn 日志)
  - `src-tauri/src/services/provider/mod.rs` (switch 路径日志)
  - `src/lib/query/mutations.ts` (useSwitchProviderMutation 强制 refetch)
  - `src/lib/query/queries.ts` (useProvidersQuery 事件桥)

## ADDED Requirements

### Requirement: 切换按钮必须使后端 select_providers 与前端 UI 一致
The system SHALL ensure that after a successful `switch_provider` Tauri command, the next incoming HTTP request is routed to the newly selected provider, AND the frontend UI reflects the new "current" provider within one refetch cycle.

#### Scenario: 切换成功，下一次请求落到新 provider
- **WHEN** 用户点击某 provider 的"启用"按钮
- **THEN** 后端 `ProviderService::switch` 立即更新 `db.current_provider` 与本地 `settings.current_provider_*`
- **THEN** 紧接着的客户端请求在 `select_providers` 中返回的列表首项 == 新 provider
- **THEN** 前端 `useProvidersQuery` 在 1 秒内（不依赖 `refetchInterval`）反映出 `isCurrent` 变化

#### Scenario: 切换失败时禁止静默成功
- **WHEN** `switch_provider` 早返回（official blocked、provider not found、hot switch 失败）
- **THEN** 返回 `Err` 且前端 mutation `onError` 触发
- **THEN** UI 保持切换前的 `isCurrent` 状态

### Requirement: 模型映射在"无配置"时必须发出可观测信号
The system SHALL emit a `WARN` log when `apply_model_mapping` is called with a provider that has no `ANTHROPIC_*_MODEL` env mapping and the request body contains a non-trivial model name.

#### Scenario: 第三方 OpenAI 供应商未配置模型映射
- **WHEN** 当前 provider 的 `settings_config.env` 不含 `ANTHROPIC_DEFAULT_SONNET_MODEL` 等字段
- **AND** 请求体 `model` 字段是 `claude-sonnet-4-6` / `claude-opus-4-*` / `claude-haiku-*`
- **THEN** `apply_model_mapping` 走"无映射，保持原样"分支
- **THEN** 后端输出 `WARN [ModelMapper] provider=<id> 没有模型映射，原样透传 model=<original>` 日志

### Requirement: 故障转移关闭 + 当前 provider 不存在时必须返回明确错误
The system SHALL NOT silently return an empty provider list when auto_failover is disabled and current provider is missing.

#### Scenario: auto_failover_enabled=false 且 current provider 已被删除
- **WHEN** `select_providers("claude")` 在 auto_failover_enabled=false 分支找不到 current provider
- **THEN** 返回 `Err(NoProvidersConfigured)`，而不是返回空 Vec
- **THEN** 上层 handler 将 502 错误返回给客户端，而不是把请求路由到默认 fallback

## MODIFIED Requirements

### Requirement: useSwitchProviderMutation 切换后立即 refetch
- **原行为**: `onSuccess` 调用 `invalidateQueries`，依赖 10s `refetchInterval` 自动刷新
- **新行为**: `onSuccess` 显式调用 `refetchQueries` 立即刷新 `["providers", appId]` 和 `["proxyStatus"]`（如果代理运行中）
- **理由**: 当前行为导致 UI 长时间显示旧的 `isCurrent`，与后端实际状态脱节

### Requirement: select_providers 诊断日志
- **原行为**: 关闭故障转移分支仅在结果为空时打 warn
- **新行为**: 在成功选择时也打 debug 日志，包含选中的 provider id、app_type、auto_failover_enabled
- **理由**: 故障排查时需要快速定位"路由命中了哪个 provider"

## REMOVED Requirements
无。

## Non-Goals
- 不修改 `apply_model_mapping` 的回退行为（保持原样透传）—— 仅增加可观测性
- 不重构故障转移队列顺序
- 不引入新的 IPC 通道（仅复用现有事件 + refetch）
