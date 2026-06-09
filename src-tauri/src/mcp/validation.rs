//! MCP 服务器配置验证模块

use serde_json::Value;

use crate::error::AppError;

/// 基础校验：允许 stdio/http/sse；或省略 type（视为 stdio）。对应必填字段存在
pub fn validate_server_spec(spec: &Value) -> Result<(), AppError> {
    if !spec.is_object() {
        return Err(AppError::McpValidation(
            "MCP 服务器连接定义必须为 JSON 对象".into(),
        ));
    }
    // 支持三种：stdio/http/sse；若缺省 type 则按 stdio 处理（与社区常见 .mcp.json 一致）
    let typ = spec.get("type").and_then(|x| x.as_str()).unwrap_or("stdio");
    let (required_field, type_label) = match typ {
        "stdio" => ("command", "stdio"),
        "http" => ("url", "http"),
        "sse" => ("url", "sse"),
        _ => {
            return Err(AppError::McpValidation(
                "MCP 服务器 type 必须是 'stdio'、'http' 或 'sse'（或省略表示 stdio）".into(),
            ));
        }
    };
    let value = spec.get(required_field).and_then(|x| x.as_str()).unwrap_or("");
    if value.trim().is_empty() {
        return Err(AppError::McpValidation(format!(
            "{type_label} 类型的 MCP 服务器缺少 {required_field} 字段"
        )));
    }
    Ok(())
}

/// 从 MCP 条目中提取服务器规范
pub fn extract_server_spec(entry: &Value) -> Result<Value, AppError> {
    let obj = entry
        .as_object()
        .ok_or_else(|| AppError::McpValidation("MCP 服务器条目必须为 JSON 对象".into()))?;
    let server = obj
        .get("server")
        .ok_or_else(|| AppError::McpValidation("MCP 服务器条目缺少 server 字段".into()))?;

    if !server.is_object() {
        return Err(AppError::McpValidation(
            "MCP 服务器 server 字段必须为 JSON 对象".into(),
        ));
    }

    Ok(server.clone())
}
