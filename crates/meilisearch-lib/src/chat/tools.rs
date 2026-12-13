//! Tool execution types for chat completions.
//!
//! This module provides types for defining and executing tools (functions) that
//! LLMs can invoke during chat completions. Tools enable the LLM to perform
//! actions like searching indexes, retrieving data, or executing custom logic.

use serde::{Deserialize, Serialize};

use super::completions::{Message, Role};

// ============================================================================
// Tool Definition
// ============================================================================

/// A tool/function that can be invoked by the LLM.
///
/// Tools are defined with a name, description, and JSON Schema parameters.
/// The LLM uses this information to decide when and how to call the tool.
///
/// # Example
///
/// ```rust
/// use meilisearch_lib::Tool;
/// use serde_json::json;
///
/// let search_tool = Tool::new(
///     "search",
///     "Search the product catalog",
///     json!({
///         "type": "object",
///         "properties": {
///             "query": {
///                 "type": "string",
///                 "description": "The search query"
///             },
///             "limit": {
///                 "type": "integer",
///                 "description": "Maximum results to return"
///             }
///         },
///         "required": ["query"]
///     }),
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    /// The name of the tool (function identifier).
    pub name: String,
    /// A description of what the tool does.
    pub description: String,
    /// JSON Schema defining the tool's parameters.
    pub parameters: serde_json::Value,
}

impl Tool {
    /// Create a new tool definition.
    ///
    /// # Arguments
    ///
    /// * `name` - The tool name (used as function identifier)
    /// * `description` - Human-readable description of what the tool does
    /// * `parameters` - JSON Schema defining expected parameters
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
    ) -> Self {
        Self { name: name.into(), description: description.into(), parameters }
    }
}

// ============================================================================
// Tool Call
// ============================================================================

/// An LLM's request to invoke a tool.
///
/// When the LLM decides to use a tool, it generates a `ToolCall` with
/// the tool name and arguments. The application then executes the tool
/// and returns a `ToolResult`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    /// Unique identifier for this tool call.
    pub id: String,
    /// Name of the tool to invoke.
    pub name: String,
    /// Arguments to pass to the tool (as JSON).
    pub arguments: serde_json::Value,
}

// ============================================================================
// Tool Result
// ============================================================================

/// Result of executing a tool.
///
/// After a tool is executed, a `ToolResult` is created to send back
/// to the LLM. The result can indicate success with content or an error.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// The ID of the tool call this result corresponds to.
    pub tool_call_id: String,
    /// The content/output of the tool execution.
    pub content: String,
    /// Whether this result represents an error.
    pub is_error: bool,
}

impl ToolResult {
    /// Create a successful tool result.
    ///
    /// # Arguments
    ///
    /// * `tool_call_id` - The ID of the tool call being responded to
    /// * `content` - The successful output content
    pub fn success(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self { tool_call_id: tool_call_id.into(), content: content.into(), is_error: false }
    }

    /// Create an error tool result.
    ///
    /// # Arguments
    ///
    /// * `tool_call_id` - The ID of the tool call being responded to
    /// * `message` - The error message
    pub fn error(tool_call_id: impl Into<String>, message: impl Into<String>) -> Self {
        Self { tool_call_id: tool_call_id.into(), content: message.into(), is_error: true }
    }
}

// ============================================================================
// Tool Choice
// ============================================================================

/// Specifies how the LLM should use tools.
///
/// This controls whether tools are optional, required, or disabled.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ToolChoice {
    /// Let the LLM decide whether to use tools.
    #[default]
    Auto,
    /// Do not use any tools.
    None,
    /// Force the LLM to use a tool.
    Required,
    /// Force the LLM to use a specific tool by name.
    #[serde(rename = "specific")]
    Specific(String),
}

// ============================================================================
// Tool Executor
// ============================================================================

/// Trait for executing tool calls.
///
/// Implement this trait to define custom tool execution logic.
/// The executor receives a `ToolCall` and returns a `ToolResult`.
///
/// # Example
///
/// ```rust,ignore
/// use async_trait::async_trait;
/// use meilisearch_lib::chat::{ToolCall, ToolResult, ToolExecutor};
///
/// struct SearchExecutor {
///     client: MeilisearchClient,
/// }
///
/// #[async_trait]
/// impl ToolExecutor for SearchExecutor {
///     async fn execute(&self, call: &ToolCall) -> ToolResult {
///         match call.name.as_str() {
///             "search" => {
///                 let query = call.arguments["query"].as_str().unwrap_or("");
///                 match self.client.search(query).await {
///                     Ok(results) => ToolResult::success(&call.id, results),
///                     Err(e) => ToolResult::error(&call.id, e.to_string()),
///                 }
///             }
///             _ => ToolResult::error(&call.id, "Unknown tool"),
///         }
///     }
/// }
/// ```
#[async_trait::async_trait]
pub trait ToolExecutor: Send + Sync {
    /// Execute a tool call and return the result.
    ///
    /// # Arguments
    ///
    /// * `call` - The tool call to execute
    ///
    /// # Returns
    ///
    /// A `ToolResult` containing the output or error message.
    async fn execute(&self, call: &ToolCall) -> ToolResult;
}

/// A wrapper that allows using async closures as `ToolExecutor`.
///
/// This enables creating executors from closures without defining a full struct.
/// The closure receives a cloned `ToolCall` to avoid lifetime issues.
///
/// # Example
///
/// ```rust,ignore
/// use meilisearch_lib::chat::{ToolCall, ToolResult, FnToolExecutor};
///
/// let executor = FnToolExecutor::new(|call: ToolCall| async move {
///     ToolResult::success(&call.id, "Executed!")
/// });
/// ```
pub struct FnToolExecutor<F> {
    func: F,
}

impl<F> FnToolExecutor<F> {
    /// Create a new function-based tool executor.
    pub fn new(func: F) -> Self {
        Self { func }
    }
}

#[async_trait::async_trait]
impl<F, Fut> ToolExecutor for FnToolExecutor<F>
where
    F: Fn(ToolCall) -> Fut + Send + Sync,
    Fut: std::future::Future<Output = ToolResult> + Send,
{
    async fn execute(&self, call: &ToolCall) -> ToolResult {
        (self.func)(call.clone()).await
    }
}

// ============================================================================
// OpenAI Provider Conversion Functions
// ============================================================================

/// Convert library tools to OpenAI ChatCompletionTool format.
///
/// Each tool is converted to an OpenAI-compatible function tool with
/// the name, description, and JSON Schema parameters.
///
/// # Example
///
/// ```rust,ignore
/// use meilisearch_lib::chat::tools::{Tool, convert_tools_to_openai};
/// use serde_json::json;
///
/// let tools = vec![
///     Tool::new("search", "Search products", json!({"type": "object"})),
/// ];
///
/// let openai_tools = convert_tools_to_openai(&tools);
/// assert_eq!(openai_tools.len(), 1);
/// assert_eq!(openai_tools[0].function.name, "search");
/// ```
pub fn convert_tools_to_openai(
    tools: &[Tool],
) -> Vec<async_openai::types::ChatCompletionTool> {
    tools
        .iter()
        .map(|tool| async_openai::types::ChatCompletionTool {
            r#type: async_openai::types::ChatCompletionToolType::Function,
            function: async_openai::types::FunctionObject {
                name: tool.name.clone(),
                description: Some(tool.description.clone()),
                parameters: Some(tool.parameters.clone()),
                strict: None,
            },
        })
        .collect()
}

/// Parse tool calls from an OpenAI chat completion response.
///
/// Extracts tool calls from `choices[0].message.tool_calls` in the response JSON.
/// Each tool call has: id, type: "function", function: { name, arguments }.
///
/// # Arguments
///
/// * `response` - The raw JSON response from OpenAI's chat completion API
///
/// # Returns
///
/// A vector of `ToolCall` structs parsed from the response. Returns an empty
/// vector if no tool calls are present or if parsing fails.
///
/// # Example
///
/// ```rust,ignore
/// use meilisearch_lib::chat::tools::parse_openai_tool_calls;
/// use serde_json::json;
///
/// let response = json!({
///     "choices": [{
///         "message": {
///             "tool_calls": [{
///                 "id": "call_123",
///                 "type": "function",
///                 "function": {
///                     "name": "search",
///                     "arguments": "{\"query\": \"laptop\"}"
///                 }
///             }]
///         }
///     }]
/// });
///
/// let calls = parse_openai_tool_calls(&response);
/// assert_eq!(calls.len(), 1);
/// assert_eq!(calls[0].name, "search");
/// ```
pub fn parse_openai_tool_calls(response: &serde_json::Value) -> Vec<ToolCall> {
    let tool_calls = match response["choices"]
        .get(0)
        .and_then(|choice| choice["message"]["tool_calls"].as_array())
    {
        Some(calls) => calls,
        None => return Vec::new(),
    };

    tool_calls
        .iter()
        .filter_map(|tc| {
            let id = tc["id"].as_str()?.to_string();
            let name = tc["function"]["name"].as_str()?.to_string();
            let arguments_str = tc["function"]["arguments"].as_str()?;

            // Parse arguments string as JSON Value
            let arguments = serde_json::from_str(arguments_str).unwrap_or_else(|_| {
                // If parsing fails, wrap the raw string in a JSON value
                serde_json::Value::String(arguments_str.to_string())
            });

            Some(ToolCall { id, name, arguments })
        })
        .collect()
}

/// Format tool results as OpenAI tool messages.
///
/// Creates Message structs with role=Tool that can be added to the conversation.
/// For error results, the content is prefixed with "Error: ".
///
/// # Arguments
///
/// * `results` - The tool results to format
///
/// # Returns
///
/// A vector of `Message` structs ready to be added to the conversation.
///
/// # Example
///
/// ```rust,ignore
/// use meilisearch_lib::chat::tools::{ToolResult, format_tool_results_openai};
///
/// let results = vec![
///     ToolResult::success("call_123", "Found 5 products"),
///     ToolResult::error("call_456", "Index not found"),
/// ];
///
/// let messages = format_tool_results_openai(&results);
/// assert_eq!(messages.len(), 2);
/// assert_eq!(messages[0].content, "Found 5 products");
/// assert_eq!(messages[1].content, "Error: Index not found");
/// ```
pub fn format_tool_results_openai(results: &[ToolResult]) -> Vec<Message> {
    results
        .iter()
        .map(|result| {
            let content = if result.is_error {
                format!("Error: {}", result.content)
            } else {
                result.content.clone()
            };

            Message {
                role: Role::Tool,
                content,
                tool_call_id: Some(result.tool_call_id.clone()),
            }
        })
        .collect()
}

// ============================================================================
// Anthropic Provider Conversion
// ============================================================================

/// Anthropic tool definition format.
///
/// This struct represents how tools are defined in Anthropic's API format.
/// The main difference from our `Tool` struct is that Anthropic uses
/// `input_schema` instead of `parameters`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicTool {
    /// The name of the tool.
    pub name: String,
    /// Optional description of what the tool does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// JSON Schema defining the tool's input parameters.
    pub input_schema: serde_json::Value,
}

/// Anthropic content block for tool results.
///
/// Anthropic uses a tagged union (`type` field) to distinguish content blocks.
/// This enum represents the blocks we need to send tool results back to the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AnthropicContentBlock {
    /// A text content block.
    #[serde(rename = "text")]
    Text { text: String },
    /// A tool result content block.
    #[serde(rename = "tool_result")]
    ToolResult {
        /// The ID of the tool_use block this result corresponds to.
        tool_use_id: String,
        /// The content/output of the tool execution.
        content: String,
        /// Whether this result represents an error.
        #[serde(skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
}

/// Convert library tools to Anthropic tool format.
///
/// Transforms our internal `Tool` definitions into the format expected by
/// Anthropic's API. The main difference is the field name: our `parameters`
/// becomes Anthropic's `input_schema`.
///
/// # Arguments
///
/// * `tools` - Slice of tools to convert
///
/// # Returns
///
/// A vector of `AnthropicTool` structs ready for the Anthropic API.
///
/// # Example
///
/// ```rust
/// use meilisearch_lib::{Tool, convert_tools_to_anthropic};
/// use serde_json::json;
///
/// let tools = vec![
///     Tool::new("search", "Search the index", json!({"type": "object"})),
/// ];
/// let anthropic_tools = convert_tools_to_anthropic(&tools);
/// assert_eq!(anthropic_tools[0].name, "search");
/// assert!(anthropic_tools[0].description.is_some());
/// ```
pub fn convert_tools_to_anthropic(tools: &[Tool]) -> Vec<AnthropicTool> {
    tools
        .iter()
        .map(|tool| AnthropicTool {
            name: tool.name.clone(),
            description: Some(tool.description.clone()),
            input_schema: tool.parameters.clone(),
        })
        .collect()
}

/// Parse tool calls from an Anthropic message response.
///
/// Extracts `tool_use` blocks from the `content` array in an Anthropic response
/// and converts them to our internal `ToolCall` format.
///
/// Anthropic responses have a structure like:
/// ```json
/// {
///   "content": [
///     { "type": "text", "text": "..." },
///     { "type": "tool_use", "id": "...", "name": "...", "input": {...} }
///   ]
/// }
/// ```
///
/// # Arguments
///
/// * `response` - The Anthropic API response as a JSON value
///
/// # Returns
///
/// A vector of `ToolCall` structs extracted from the response.
/// Returns an empty vector if no tool_use blocks are found or if parsing fails.
///
/// # Example
///
/// ```rust
/// use meilisearch_lib::parse_anthropic_tool_calls;
/// use serde_json::json;
///
/// let response = json!({
///     "content": [
///         { "type": "tool_use", "id": "toolu_123", "name": "search", "input": {"q": "test"} }
///     ]
/// });
/// let calls = parse_anthropic_tool_calls(&response);
/// assert_eq!(calls.len(), 1);
/// assert_eq!(calls[0].name, "search");
/// ```
pub fn parse_anthropic_tool_calls(response: &serde_json::Value) -> Vec<ToolCall> {
    let Some(content) = response.get("content").and_then(|c| c.as_array()) else {
        return Vec::new();
    };

    content
        .iter()
        .filter_map(|block| {
            // Check if this is a tool_use block
            let block_type = block.get("type")?.as_str()?;
            if block_type != "tool_use" {
                return None;
            }

            // Extract the required fields
            let id = block.get("id")?.as_str()?.to_string();
            let name = block.get("name")?.as_str()?.to_string();
            // Anthropic uses "input" instead of "arguments"
            let arguments = block
                .get("input")
                .cloned()
                .unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

            Some(ToolCall { id, name, arguments })
        })
        .collect()
}

/// Format tool results as Anthropic tool_result content blocks.
///
/// Converts our internal `ToolResult` structs into Anthropic's content block
/// format for sending tool execution results back to the API.
///
/// # Arguments
///
/// * `results` - Slice of tool results to format
///
/// # Returns
///
/// A vector of `AnthropicContentBlock::ToolResult` variants.
///
/// # Example
///
/// ```rust
/// use meilisearch_lib::{ToolResult, format_tool_results_anthropic, AnthropicContentBlock};
///
/// let results = vec![
///     ToolResult::success("toolu_123", "Found 5 results"),
///     ToolResult::error("toolu_456", "Index not found"),
/// ];
/// let blocks = format_tool_results_anthropic(&results);
/// assert_eq!(blocks.len(), 2);
/// ```
pub fn format_tool_results_anthropic(results: &[ToolResult]) -> Vec<AnthropicContentBlock> {
    results
        .iter()
        .map(|result| AnthropicContentBlock::ToolResult {
            tool_use_id: result.tool_call_id.clone(),
            content: result.content.clone(),
            is_error: if result.is_error { Some(true) } else { None },
        })
        .collect()
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_tool_new() {
        let tool = Tool::new(
            "search",
            "Search the index",
            json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string"}
                }
            }),
        );

        assert_eq!(tool.name, "search");
        assert_eq!(tool.description, "Search the index");
        assert!(tool.parameters.is_object());
    }

    #[test]
    fn test_tool_serialization() {
        let tool = Tool::new("test", "A test tool", json!({"type": "object"}));

        let json = serde_json::to_string(&tool).unwrap();
        assert!(json.contains("\"name\":\"test\""));
        assert!(json.contains("\"description\":\"A test tool\""));

        let parsed: Tool = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.name, "test");
        assert_eq!(parsed.description, "A test tool");
    }

    #[test]
    fn test_tool_call_serialization() {
        let call = ToolCall {
            id: "call_123".to_string(),
            name: "search".to_string(),
            arguments: json!({"query": "products", "limit": 10}),
        };

        let json = serde_json::to_string(&call).unwrap();
        assert!(json.contains("\"id\":\"call_123\""));
        assert!(json.contains("\"name\":\"search\""));
        assert!(json.contains("\"query\":\"products\""));

        let parsed: ToolCall = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, "call_123");
        assert_eq!(parsed.name, "search");
        assert_eq!(parsed.arguments["limit"], 10);
    }

    #[test]
    fn test_tool_result_success() {
        let result = ToolResult::success("call_123", "Found 5 products");

        assert_eq!(result.tool_call_id, "call_123");
        assert_eq!(result.content, "Found 5 products");
        assert!(!result.is_error);
    }

    #[test]
    fn test_tool_result_error() {
        let result = ToolResult::error("call_456", "Index not found");

        assert_eq!(result.tool_call_id, "call_456");
        assert_eq!(result.content, "Index not found");
        assert!(result.is_error);
    }

    #[test]
    fn test_tool_result_serialization() {
        let result = ToolResult::success("call_789", "Success");

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"tool_call_id\":\"call_789\""));
        assert!(json.contains("\"content\":\"Success\""));
        assert!(json.contains("\"is_error\":false"));

        let parsed: ToolResult = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.tool_call_id, "call_789");
        assert!(!parsed.is_error);
    }

    #[test]
    fn test_tool_choice_default() {
        let choice = ToolChoice::default();
        assert_eq!(choice, ToolChoice::Auto);
    }

    #[test]
    fn test_tool_choice_serialization() {
        // Auto
        let auto_json = serde_json::to_string(&ToolChoice::Auto).unwrap();
        assert_eq!(auto_json, "\"auto\"");

        // None
        let none_json = serde_json::to_string(&ToolChoice::None).unwrap();
        assert_eq!(none_json, "\"none\"");

        // Required
        let required_json = serde_json::to_string(&ToolChoice::Required).unwrap();
        assert_eq!(required_json, "\"required\"");

        // Specific
        let specific_json =
            serde_json::to_string(&ToolChoice::Specific("search".to_string())).unwrap();
        assert_eq!(specific_json, "{\"specific\":\"search\"}");
    }

    #[test]
    fn test_tool_choice_deserialization() {
        let auto: ToolChoice = serde_json::from_str("\"auto\"").unwrap();
        assert_eq!(auto, ToolChoice::Auto);

        let none: ToolChoice = serde_json::from_str("\"none\"").unwrap();
        assert_eq!(none, ToolChoice::None);

        let required: ToolChoice = serde_json::from_str("\"required\"").unwrap();
        assert_eq!(required, ToolChoice::Required);

        let specific: ToolChoice = serde_json::from_str("{\"specific\":\"lookup\"}").unwrap();
        assert_eq!(specific, ToolChoice::Specific("lookup".to_string()));
    }

    #[tokio::test]
    async fn test_fn_tool_executor() {
        let executor = FnToolExecutor::new(|call: ToolCall| async move {
            ToolResult::success(&call.id, format!("Executed: {}", call.name))
        });

        let call =
            ToolCall { id: "test_id".to_string(), name: "my_tool".to_string(), arguments: json!({}) };

        let result = executor.execute(&call).await;

        assert_eq!(result.tool_call_id, "test_id");
        assert_eq!(result.content, "Executed: my_tool");
        assert!(!result.is_error);
    }

    // ========================================================================
    // OpenAI Conversion Tests
    // ========================================================================

    #[test]
    fn test_convert_single_tool_to_openai() {
        let tool = Tool::new(
            "search",
            "Search the product catalog",
            json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Search query"},
                    "limit": {"type": "integer", "description": "Max results"}
                },
                "required": ["query"]
            }),
        );

        let openai_tools = convert_tools_to_openai(&[tool]);

        assert_eq!(openai_tools.len(), 1);
        assert_eq!(
            openai_tools[0].r#type,
            async_openai::types::ChatCompletionToolType::Function
        );
        assert_eq!(openai_tools[0].function.name, "search");
        assert_eq!(
            openai_tools[0].function.description,
            Some("Search the product catalog".to_string())
        );
        assert!(openai_tools[0].function.parameters.is_some());
        assert!(openai_tools[0].function.strict.is_none());
    }

    #[test]
    fn test_convert_multiple_tools_to_openai() {
        let tools = vec![
            Tool::new("search", "Search products", json!({"type": "object"})),
            Tool::new("get_details", "Get product details", json!({"type": "object"})),
            Tool::new("add_to_cart", "Add item to cart", json!({"type": "object"})),
        ];

        let openai_tools = convert_tools_to_openai(&tools);

        assert_eq!(openai_tools.len(), 3);
        assert_eq!(openai_tools[0].function.name, "search");
        assert_eq!(openai_tools[1].function.name, "get_details");
        assert_eq!(openai_tools[2].function.name, "add_to_cart");

        // All should be Function type
        for tool in &openai_tools {
            assert_eq!(
                tool.r#type,
                async_openai::types::ChatCompletionToolType::Function
            );
        }
    }

    #[test]
    fn test_convert_empty_tools_to_openai() {
        let tools: Vec<Tool> = vec![];
        let openai_tools = convert_tools_to_openai(&tools);
        assert!(openai_tools.is_empty());
    }

    #[test]
    fn test_parse_openai_tool_calls_single() {
        let response = json!({
            "id": "chatcmpl-123",
            "object": "chat.completion",
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_abc123",
                        "type": "function",
                        "function": {
                            "name": "search",
                            "arguments": "{\"query\": \"laptop\", \"limit\": 5}"
                        }
                    }]
                },
                "finish_reason": "tool_calls"
            }]
        });

        let calls = parse_openai_tool_calls(&response);

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_abc123");
        assert_eq!(calls[0].name, "search");
        assert_eq!(calls[0].arguments["query"], "laptop");
        assert_eq!(calls[0].arguments["limit"], 5);
    }

    #[test]
    fn test_parse_openai_tool_calls_multiple() {
        let response = json!({
            "choices": [{
                "message": {
                    "tool_calls": [
                        {
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "search",
                                "arguments": "{\"query\": \"phone\"}"
                            }
                        },
                        {
                            "id": "call_2",
                            "type": "function",
                            "function": {
                                "name": "get_weather",
                                "arguments": "{\"city\": \"NYC\"}"
                            }
                        }
                    ]
                }
            }]
        });

        let calls = parse_openai_tool_calls(&response);

        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].id, "call_1");
        assert_eq!(calls[0].name, "search");
        assert_eq!(calls[1].id, "call_2");
        assert_eq!(calls[1].name, "get_weather");
        assert_eq!(calls[1].arguments["city"], "NYC");
    }

    #[test]
    fn test_parse_openai_tool_calls_no_tools() {
        let response = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "Hello! How can I help you?"
                }
            }]
        });

        let calls = parse_openai_tool_calls(&response);
        assert!(calls.is_empty());
    }

    #[test]
    fn test_parse_openai_tool_calls_empty_array() {
        let response = json!({
            "choices": [{
                "message": {
                    "tool_calls": []
                }
            }]
        });

        let calls = parse_openai_tool_calls(&response);
        assert!(calls.is_empty());
    }

    #[test]
    fn test_parse_openai_tool_calls_invalid_json_arguments() {
        let response = json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "id": "call_bad",
                        "type": "function",
                        "function": {
                            "name": "test",
                            "arguments": "not valid json"
                        }
                    }]
                }
            }]
        });

        let calls = parse_openai_tool_calls(&response);

        // Should still parse but arguments will be a string
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_bad");
        assert_eq!(calls[0].name, "test");
        // Invalid JSON is wrapped as a string value
        assert_eq!(calls[0].arguments, json!("not valid json"));
    }

    #[test]
    fn test_parse_openai_tool_calls_missing_choices() {
        let response = json!({
            "id": "chatcmpl-123",
            "object": "chat.completion"
        });

        let calls = parse_openai_tool_calls(&response);
        assert!(calls.is_empty());
    }

    #[test]
    fn test_format_tool_results_openai_success() {
        let results = vec![ToolResult::success("call_123", "Found 5 products matching your query")];

        let messages = format_tool_results_openai(&results);

        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].role, Role::Tool);
        assert_eq!(messages[0].content, "Found 5 products matching your query");
        assert_eq!(messages[0].tool_call_id, Some("call_123".to_string()));
    }

    #[test]
    fn test_format_tool_results_openai_error() {
        let results = vec![ToolResult::error("call_456", "Index not found")];

        let messages = format_tool_results_openai(&results);

        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].role, Role::Tool);
        assert_eq!(messages[0].content, "Error: Index not found");
        assert_eq!(messages[0].tool_call_id, Some("call_456".to_string()));
    }

    #[test]
    fn test_format_tool_results_openai_mixed() {
        let results = vec![
            ToolResult::success("call_1", "Success result"),
            ToolResult::error("call_2", "Something went wrong"),
            ToolResult::success("call_3", "Another success"),
        ];

        let messages = format_tool_results_openai(&results);

        assert_eq!(messages.len(), 3);

        // First - success
        assert_eq!(messages[0].role, Role::Tool);
        assert_eq!(messages[0].content, "Success result");
        assert_eq!(messages[0].tool_call_id, Some("call_1".to_string()));

        // Second - error
        assert_eq!(messages[1].role, Role::Tool);
        assert_eq!(messages[1].content, "Error: Something went wrong");
        assert_eq!(messages[1].tool_call_id, Some("call_2".to_string()));

        // Third - success
        assert_eq!(messages[2].role, Role::Tool);
        assert_eq!(messages[2].content, "Another success");
        assert_eq!(messages[2].tool_call_id, Some("call_3".to_string()));
    }

    #[test]
    fn test_format_tool_results_openai_empty() {
        let results: Vec<ToolResult> = vec![];
        let messages = format_tool_results_openai(&results);
        assert!(messages.is_empty());
    }

    #[test]
    fn test_format_tool_results_openai_serialization() {
        let results = vec![ToolResult::success("call_test", "Test content")];
        let messages = format_tool_results_openai(&results);

        // Verify the message can be serialized to JSON (for API requests)
        let json_val = serde_json::to_value(&messages[0]).unwrap();
        assert_eq!(json_val["role"], "tool");
        assert_eq!(json_val["content"], "Test content");
        assert_eq!(json_val["tool_call_id"], "call_test");
    }

    // ========================================================================
    // Anthropic Conversion Tests
    // ========================================================================

    #[test]
    fn test_convert_tools_to_anthropic() {
        let tools = vec![
            Tool::new(
                "search",
                "Search the product catalog",
                json!({
                    "type": "object",
                    "properties": {
                        "query": {"type": "string", "description": "Search query"},
                        "limit": {"type": "integer", "description": "Max results"}
                    },
                    "required": ["query"]
                }),
            ),
            Tool::new(
                "get_document",
                "Retrieve a document by ID",
                json!({
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"}
                    },
                    "required": ["id"]
                }),
            ),
        ];

        let anthropic_tools = convert_tools_to_anthropic(&tools);

        assert_eq!(anthropic_tools.len(), 2);

        // First tool
        assert_eq!(anthropic_tools[0].name, "search");
        assert_eq!(
            anthropic_tools[0].description,
            Some("Search the product catalog".to_string())
        );
        assert_eq!(anthropic_tools[0].input_schema["type"], "object");
        assert!(anthropic_tools[0].input_schema["properties"]["query"].is_object());

        // Second tool
        assert_eq!(anthropic_tools[1].name, "get_document");
        assert_eq!(
            anthropic_tools[1].description,
            Some("Retrieve a document by ID".to_string())
        );
    }

    #[test]
    fn test_convert_tools_to_anthropic_empty() {
        let tools: Vec<Tool> = vec![];
        let anthropic_tools = convert_tools_to_anthropic(&tools);
        assert!(anthropic_tools.is_empty());
    }

    #[test]
    fn test_anthropic_tool_serialization() {
        let tool = AnthropicTool {
            name: "search".to_string(),
            description: Some("Search products".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "q": {"type": "string"}
                }
            }),
        };

        let json_str = serde_json::to_string(&tool).unwrap();
        assert!(json_str.contains("\"name\":\"search\""));
        assert!(json_str.contains("\"description\":\"Search products\""));
        assert!(json_str.contains("\"input_schema\""));

        let parsed: AnthropicTool = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed.name, "search");
        assert_eq!(parsed.description, Some("Search products".to_string()));
    }

    #[test]
    fn test_anthropic_tool_serialization_no_description() {
        let tool = AnthropicTool {
            name: "simple_tool".to_string(),
            description: None,
            input_schema: json!({"type": "object"}),
        };

        let json_str = serde_json::to_string(&tool).unwrap();
        // Description should be skipped when None
        assert!(!json_str.contains("description"));
    }

    #[test]
    fn test_parse_anthropic_tool_calls_single() {
        let response = json!({
            "id": "msg_01ABC",
            "type": "message",
            "model": "claude-sonnet-4-20250514",
            "content": [
                {
                    "type": "tool_use",
                    "id": "toolu_01XYZ",
                    "name": "_meiliSearchInIndex",
                    "input": {
                        "index_uid": "movies",
                        "q": "science fiction"
                    }
                }
            ],
            "stop_reason": "tool_use"
        });

        let calls = parse_anthropic_tool_calls(&response);

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "toolu_01XYZ");
        assert_eq!(calls[0].name, "_meiliSearchInIndex");
        assert_eq!(calls[0].arguments["index_uid"], "movies");
        assert_eq!(calls[0].arguments["q"], "science fiction");
    }

    #[test]
    fn test_parse_anthropic_tool_calls_multiple() {
        let response = json!({
            "content": [
                {
                    "type": "text",
                    "text": "I'll search for movies and books."
                },
                {
                    "type": "tool_use",
                    "id": "toolu_movies",
                    "name": "search_movies",
                    "input": {"query": "action"}
                },
                {
                    "type": "tool_use",
                    "id": "toolu_books",
                    "name": "search_books",
                    "input": {"query": "thriller", "limit": 5}
                }
            ]
        });

        let calls = parse_anthropic_tool_calls(&response);

        assert_eq!(calls.len(), 2);

        assert_eq!(calls[0].id, "toolu_movies");
        assert_eq!(calls[0].name, "search_movies");
        assert_eq!(calls[0].arguments["query"], "action");

        assert_eq!(calls[1].id, "toolu_books");
        assert_eq!(calls[1].name, "search_books");
        assert_eq!(calls[1].arguments["query"], "thriller");
        assert_eq!(calls[1].arguments["limit"], 5);
    }

    #[test]
    fn test_parse_anthropic_tool_calls_text_only() {
        let response = json!({
            "content": [
                {
                    "type": "text",
                    "text": "I don't need to use any tools for this."
                }
            ]
        });

        let calls = parse_anthropic_tool_calls(&response);
        assert!(calls.is_empty());
    }

    #[test]
    fn test_parse_anthropic_tool_calls_no_content() {
        let response = json!({
            "id": "msg_123",
            "type": "message"
        });

        let calls = parse_anthropic_tool_calls(&response);
        assert!(calls.is_empty());
    }

    #[test]
    fn test_parse_anthropic_tool_calls_empty_input() {
        let response = json!({
            "content": [
                {
                    "type": "tool_use",
                    "id": "toolu_noargs",
                    "name": "get_time"
                }
            ]
        });

        let calls = parse_anthropic_tool_calls(&response);

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "toolu_noargs");
        assert_eq!(calls[0].name, "get_time");
        assert!(calls[0].arguments.is_object());
        assert!(calls[0].arguments.as_object().unwrap().is_empty());
    }

    #[test]
    fn test_format_tool_results_anthropic_success() {
        let results = vec![ToolResult::success(
            "toolu_123",
            r#"{"hits": [{"title": "The Matrix"}], "estimatedTotalHits": 1}"#,
        )];

        let blocks = format_tool_results_anthropic(&results);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            AnthropicContentBlock::ToolResult { tool_use_id, content, is_error } => {
                assert_eq!(tool_use_id, "toolu_123");
                assert!(content.contains("The Matrix"));
                assert!(is_error.is_none());
            }
            _ => panic!("Expected ToolResult block"),
        }
    }

    #[test]
    fn test_format_tool_results_anthropic_error() {
        let results = vec![ToolResult::error("toolu_456", "Index 'unknown' not found")];

        let blocks = format_tool_results_anthropic(&results);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            AnthropicContentBlock::ToolResult { tool_use_id, content, is_error } => {
                assert_eq!(tool_use_id, "toolu_456");
                assert_eq!(content, "Index 'unknown' not found");
                assert_eq!(*is_error, Some(true));
            }
            _ => panic!("Expected ToolResult block"),
        }
    }

    #[test]
    fn test_format_tool_results_anthropic_mixed() {
        let results = vec![
            ToolResult::success("toolu_1", "Found 10 results"),
            ToolResult::error("toolu_2", "Permission denied"),
            ToolResult::success("toolu_3", "Document retrieved"),
        ];

        let blocks = format_tool_results_anthropic(&results);

        assert_eq!(blocks.len(), 3);

        // First: success
        match &blocks[0] {
            AnthropicContentBlock::ToolResult { tool_use_id, is_error, .. } => {
                assert_eq!(tool_use_id, "toolu_1");
                assert!(is_error.is_none());
            }
            _ => panic!("Expected ToolResult"),
        }

        // Second: error
        match &blocks[1] {
            AnthropicContentBlock::ToolResult { tool_use_id, is_error, .. } => {
                assert_eq!(tool_use_id, "toolu_2");
                assert_eq!(*is_error, Some(true));
            }
            _ => panic!("Expected ToolResult"),
        }

        // Third: success
        match &blocks[2] {
            AnthropicContentBlock::ToolResult { tool_use_id, is_error, .. } => {
                assert_eq!(tool_use_id, "toolu_3");
                assert!(is_error.is_none());
            }
            _ => panic!("Expected ToolResult"),
        }
    }

    #[test]
    fn test_anthropic_content_block_serialization() {
        // Test Text block
        let text_block = AnthropicContentBlock::Text { text: "Hello, world!".to_string() };
        let text_json = serde_json::to_string(&text_block).unwrap();
        assert!(text_json.contains("\"type\":\"text\""));
        assert!(text_json.contains("\"text\":\"Hello, world!\""));

        // Test ToolResult block (success)
        let result_block = AnthropicContentBlock::ToolResult {
            tool_use_id: "toolu_abc".to_string(),
            content: "Search results".to_string(),
            is_error: None,
        };
        let result_json = serde_json::to_string(&result_block).unwrap();
        assert!(result_json.contains("\"type\":\"tool_result\""));
        assert!(result_json.contains("\"tool_use_id\":\"toolu_abc\""));
        assert!(result_json.contains("\"content\":\"Search results\""));
        assert!(!result_json.contains("is_error")); // Should be skipped when None

        // Test ToolResult block (error)
        let error_block = AnthropicContentBlock::ToolResult {
            tool_use_id: "toolu_xyz".to_string(),
            content: "Something went wrong".to_string(),
            is_error: Some(true),
        };
        let error_json = serde_json::to_string(&error_block).unwrap();
        assert!(error_json.contains("\"is_error\":true"));
    }

    #[test]
    fn test_anthropic_content_block_deserialization() {
        // Text block
        let text_json = r#"{"type":"text","text":"Hello"}"#;
        let text_block: AnthropicContentBlock = serde_json::from_str(text_json).unwrap();
        match text_block {
            AnthropicContentBlock::Text { text } => assert_eq!(text, "Hello"),
            _ => panic!("Expected Text block"),
        }

        // ToolResult block
        let result_json =
            r#"{"type":"tool_result","tool_use_id":"toolu_123","content":"Done","is_error":true}"#;
        let result_block: AnthropicContentBlock = serde_json::from_str(result_json).unwrap();
        match result_block {
            AnthropicContentBlock::ToolResult { tool_use_id, content, is_error } => {
                assert_eq!(tool_use_id, "toolu_123");
                assert_eq!(content, "Done");
                assert_eq!(is_error, Some(true));
            }
            _ => panic!("Expected ToolResult block"),
        }
    }
}
