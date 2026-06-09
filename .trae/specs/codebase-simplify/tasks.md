# Tasks

> 工作流：每个 Phase 由一个或多个 sub-agent 并行执行。同一 Phase 内文件按"最近修改 + 高频路径"优先级排序。每个 Phase 完成后做对应验证。

- [x] Phase 0: 范围确认与基线
  - [x] SubTask 0.1: 跑 `git status`、`git diff --stat origin/main...HEAD`，记录"已修改 + 未提交"清单，避免本次精简与之冲突
  - [x] SubTask 0.2: 列出本批要审的 .rs / .ts / .tsx 候选文件（排除测试、资源、生成文件），写入 `tasks.md` 临时清单
  - [x] SubTask 0.3: 确认 `routing-log-bugfix` 已精简的 6 个点位的最终态（防止重复扫描）

- [x] Phase 1: 后端核心热路径（高优先级）
  - [x] SubTask 1.1: `src-tauri/src/services/provider/mod.rs` —— 重点扫 `switch` / `switch_normal` / `add` / `update` / `delete` 五个函数里的 `if-else` 嵌套与重复 `format!`
  - [x] SubTask 1.2: `src-tauri/src/proxy/*.rs`（除 `log_codes.rs` 与 `model_mapper.rs`、`provider_router.rs`）—— 扫 handlers / forwarder / response_processor
  - [x] SubTask 1.3: `src-tauri/src/commands/*.rs` —— 扫 IPC 入口里的 `match` 重复 / 错误映射冗余
  - 验证: `cargo check -p cc-switch` 或代码审查 + `cargo test -p cc-switch proxy_handlers` 等

- [x] Phase 2: 前端核心热路径
  - [x] SubTask 2.1: `src/lib/query/mutations.ts` 与 `queries.ts` —— 扫重复的 `invalidateQueries` 模式与 `useEffect` deps
  - [x] SubTask 2.2: `src/App.tsx` 与 `src/main.tsx` —— 扫事件订阅 / 全局 effect
  - [x] SubTask 2.3: `src/components/providers/*.tsx` —— ProviderCard / ProviderList / ProviderForm 里的 if 嵌套
  - [x] SubTask 2.4: `src/hooks/*.ts` —— 自定义 hook 里的冗余 state 同步
  - 验证: `pnpm typecheck`（沙箱不可用时由 sub-agent 做接口核对）

- [x] Phase 3: 二级模块
  - [x] SubTask 3.1: `src-tauri/src/database/*.rs`（除 `tests.rs`）—— 扫 `match` 分支重复
  - [x] SubTask 3.2: `src-tauri/src/deeplink/*.rs` —— 5 个 deeplink 子模块的结构对称性
  - [x] SubTask 3.3: `src-tauri/src/mcp/*.rs` —— 5 个 mcp 适配器
  - [x] SubTask 3.4: `src/components/{mcp,prompts,skills,sessions,usage,settings}/*.tsx` —— UI 子模块
  - 验证: 同 Phase 1/2

- [x] Phase 4: 辅助与工具模块（低优先级，可延后）
  - [x] SubTask 4.1: `src-tauri/src/services/{env,session_usage,usage_*}.rs`
  - [x] SubTask 4.2: `src/utils/*.ts` 与 `src/lib/utils/*.ts`
  - [x] SubTask 4.3: `src/components/{ui,common,icons,env,hermes,workspace,openclaw,universal,deeplink}/**`
  - 验证: 同 Phase 1/2

- [x] Phase 5: 收尾
  - [x] SubTask 5.1: 全项目 `git diff --stat` 检查净增减：精简后总行数应 < 精简前（实测：20 文件，197 insertions(+), 394 deletions(-)，净减 197 行）
  - [x] SubTask 5.2: 跑既有 `pnpm test:unit` 与 `cargo test -p cc-switch` 全部测试 —— **沙箱不可用**：cargo 缺 glib-2.0 系统库，pnpm 缺 vitest/globals 与 node_modules；按 spec 切换为代码审查 + 局部类型核对（sub-agent 已逐改动给出等价性论证）
  - [x] SubTask 5.3: 更新 `checklist.md`，把所有 checkpoint 勾上

# Task Dependencies
- Phase 0 必须在其他 Phase 之前完成
- Phase 1 / Phase 2 可并行
- Phase 3 依赖 Phase 1/2 完成（避免重复扫描相同位置）
- Phase 4 依赖 Phase 3 完成
- Phase 5 依赖所有 Phase 完成

# Stop Conditions（任一触发即停下）
- 单次 sub-agent 输出中出现 "行为变化" 字样
- 净增行数（每 Phase 末 `git diff --shortstat`）
- 删减的代码片段被引用 ≥ 3 次
- 修改了 `routing-log-bugfix/spec.md` 中列出的 7 个不变量相关代码
- 控制流发生改变（早返回位置、错误类型、match 臂数量）

# Validation
- [ ] 每个 Phase 完成后 `git diff` 仅显示本 Phase 计划范围
- [ ] 每个 Phase 完成后通过对应 cargo / pnpm 检查（或在 `tasks.md` 记录跳过原因）
- [ ] `checklist.md` 全部勾选
- [ ] 净行数为负（代码总量下降）
