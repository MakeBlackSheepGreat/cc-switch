# 全局代码自查与精简 Spec

## Why
当前项目经过多轮迭代（最近一次为 routing-log-bugfix），存在若干在「可读性 / 一致性 / 显式性」上可压缩的点：部分日志重复、链式 Option 展开冗长、临时调试痕迹残留、若干 if-else 分支可平铺。这些不影响功能但增加维护成本。本次合并窗口适合做一次**有边界、有验证**的精简，确保核心功能与可观测信号完全保留。

## What Changes
- 对 `src-tauri/` 与 `src/` 下**非测试、非生成、非资源**文件做一轮精简 pass
- 仅做以下 5 类**纯重构**改动：
  1. 合并/删除语义重复的日志语句
  2. 折叠过深的 `if let Some / .and_then()` 链为单行或闭包
  3. 清理临时 `console.log` / 调试 `dbg!` / 多余 `let mut`
  4. 把同分支内多个独立 `if` 合并为 `match` 或 `if-else if`
  5. 删掉完全等价的 `let x = expr; x` 二次绑定
- 不引入新 API、新模块、新依赖；不改 pub 可见性；不改日志格式关键字段名；不改 i18n key

## Impact
- Affected specs: 无（本次为内部重构，不修改任何用户可见能力）
- Affected code:
  - `src-tauri/src/**/*.rs`（约 100+ 文件，按优先级分批）
  - `src/**/*.{ts,tsx}`（约 100+ 文件，按优先级分批）
  - 不动：`src-tauri/tests/`、`tests/`、`src/**/*.{test,spec}.{ts,tsx}`、`src-tauri/src/proxy/log_codes.rs`、`src/**/i18n/**`、`**/resources/**`、`**/icons/**`、`**/assets/**`、`**/target/**`、`**/dist/**`

## ADDED Requirements

### Requirement: 精简改动必须可逆且无行为差异
The system SHALL ensure that every simplification edit is:
- 行为等价（控制流、返回值、副作用与原实现完全一致）
- 局部（单文件内可独立 review）
- 可被既有测试覆盖或可被代码审查判定

#### Scenario: 删除冗余日志
- **WHEN** 两条 `log::info!` 出现在同一函数相邻分支且字段集满足 `A ⊇ B`（A 包含 B 的全部字段）
- **THEN** 删除字段较少的那条；保留字段较多的，必要时在注释中标注"替代了 X 行 Y 处的日志"

#### Scenario: 折叠 Option 链
- **WHEN** 出现 3 次以上 `.and_then(|x| ...)` 链式调用且每步都是简单字段提取
- **THEN** 抽为局部闭包（`let get = |k| map.get(k).and_then(...);`）或单行方法链
- **AND** 闭包名应说明其语义（如 `env_str`、`provider_name`），而不是 `f`/`helper`

#### Scenario: 清理临时调试痕迹
- **WHEN** 出现 `console.log(...)` / `dbg!(...)` / `println!("DEBUG ...)` 之类的非生产输出
- **AND** 没有对应的 `// TODO: remove` 或类似标记表明是有意保留
- **THEN** 删除该行

### Requirement: 精简过程必须有边界与停止条件
The system SHALL stop applying changes when any of the following guardrails trip:
- 单文件净增 > 0 行（精简只减不增）
- 单次提交触及 > 15 个文件（拆批）
- 任一 Rust pub 函数签名变化
- 任一 TS 已 export 类型/接口字段变化
- 删减的代码片段在三处及以上被引用（说明它是被共用的辅助，需要先抽公共再删）
- 控制流发生变化（如早返回位置改变、错误路径改变）

#### Scenario: 触发停止条件
- **WHEN** 实施 sub-agent 检测到上述任一情况
- **THEN** 跳过该项，**在 tasks.md 添加一项 `Blocked:` 记录原因与建议**
- **AND** 不提交部分改动到该文件

### Requirement: 验证必须在精简后进行
The system SHALL run the following checks for each batch:
- `cargo check -p cc-switch` —— 后端编译（沙箱不可用时改用代码审查 + 局部类型核对）
- `pnpm typecheck` —— 前端类型检查
- 受影响模块的既有 `cargo test -p cc-switch <module>`（如 `model_mapper`、`provider_router`）
- 既有 `pnpm test:unit` 涉及的组件快照测试（如 `AddProviderDialog`、`ProviderList`）

#### Scenario: 验证失败
- **WHEN** 任意检查失败
- **THEN** 回滚当批所有改动
- **AND** 在 `tasks.md` 添加 `Blocked:` 任务，等用户决定是否继续

## MODIFIED Requirements

### Requirement: 已通过的精简点在 checklist 中可被逐项核对
- **原行为**: 之前的合并对 `routing-log-bugfix` 内 8 个文件做了 6 处精简
- **新行为**: 此次扩展到全代码库，但**不重复**对 `routing-log-bugfix` 已精简过的位置做二次扫描（避免 churn）
- **理由**: 防止 sub-agent 重复工作

### Requirement: 与既有规格的兼容
- `routing-log-bugfix/spec.md` 定义的 7 个不变量（refetch 行为、warn 日志、error 区分）必须保持
- 本次**不得**触碰 `provider_router.rs::select_providers`、`provider/mod.rs::switch`、`model_mapper.rs::apply_model_mapping` 这三处核心诊断路径的日志字段顺序（避免破坏下游日志解析器）
- 本次**不得**移除 `useSwitchProviderMutation.onSuccess` 的 `refetchQueries` 调用

## REMOVED Requirements

无。本次纯新增规范，不删除任何既有能力。

## Non-Goals
- 不重命名模块、函数、变量
- 不修改数据库 schema / 迁移文件
- 不修改 Tauri 能力文件 / 配置文件
- 不优化性能（即便有明显的性能改进空间也跳过；本轮只做"等价的清晰化"）
- 不为既有代码补 unit test（除非不补就无法验证等价性，且能复用既有测试夹具）
- 不统一注释风格（保留各模块既有风格）
- 不修改 `src-tauri/src/proxy/log_codes.rs`（保留日志码表稳定性）
