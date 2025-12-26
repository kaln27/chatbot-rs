use clap::Parser;
use colored::*;
use dotenv::dotenv;
use futures::StreamExt;
use reqwest::Client;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use serde::{Deserialize, Serialize};
use std::env;
use std::io::Write;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// API Endpoint URL
    #[arg(short, long)]
    url: Option<String>,

    /// API Key
    #[arg(short = 'k', long)]
    api_key: Option<String>,

    /// Model ID
    #[arg(short, long)]
    model: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Message {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
}

#[derive(Serialize, Debug)]
struct Tool {
    r#type: String,
    function: Function,
}

#[derive(Serialize, Debug)]
struct Function {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct ToolCall {
    id: String,
    r#type: String,
    function: FunctionCall,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct FunctionCall {
    name: String,
    arguments: String,
}

#[derive(Serialize, Debug)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<Tool>>,
}

#[derive(Deserialize, Debug)]
struct ChatCompletionChunk {
    choices: Vec<ChunkChoice>,
}

#[derive(Deserialize, Debug)]
struct ChunkChoice {
    delta: Delta,
}

#[derive(Deserialize, Debug)]
struct Delta {
    content: Option<String>,
    reasoning_content: Option<String>,
    tool_calls: Option<Vec<DeltaToolCall>>,
}

#[derive(Deserialize, Debug, Clone)]
struct DeltaToolCall {
    index: i32,
    id: Option<String>,
    r#type: Option<String>,
    function: Option<DeltaFunctionCall>,
}

#[derive(Deserialize, Debug, Clone)]
struct DeltaFunctionCall {
    name: Option<String>,
    arguments: Option<String>,
}

fn get_tools() -> Vec<Tool> {
    vec![
        Tool {
            r#type: "function".to_string(),
            function: Function {
                name: "read_file".to_string(),
                description: "Read the contents of a file".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "The path to the file to read"
                        }
                    },
                    "required": ["path"]
                }),
            },
        },
        Tool {
            r#type: "function".to_string(),
            function: Function {
                name: "write_file".to_string(),
                description: "Write content to a file".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "The path to the file to write"
                        },
                        "content": {
                            "type": "string",
                            "description": "The content to write to the file"
                        }
                    },
                    "required": ["path", "content"]
                }),
            },
        },
    ]
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let args = Args::parse();

    let api_url = args.url
        .or_else(|| env::var("AI_API_URL").ok())
        .unwrap_or_else(|| "https://api.openai.com/v1/chat/completions".to_string());

    let api_key = args.api_key
        .or_else(|| env::var("AI_API_KEY").ok())
        .expect("API Key must be provided via --api-key or AI_API_KEY env var");

    let model = args.model
        .or_else(|| env::var("AI_MODEL_ID").ok())
        .unwrap_or_else(|| "gpt-3.5-turbo".to_string());

    println!("{}", "Configuration:".bold().cyan());
    println!("  {}: {}", "URL".bold(), api_url);
    println!("  {}: {}", "Model".bold(), model);
    // Don't print API key for security

    let client = Client::new();
    let mut messages: Vec<Message> = Vec::new();
    
    // Optional: Add a system prompt
    // messages.push(Message { role: "system".to_string(), content: "You are a helpful assistant.".to_string() });

    let mut rl = DefaultEditor::new()?;
    if rl.load_history("history.txt").is_err() {
        // No previous history
    }

    println!("{}", "Start chatting! (Type '/help' for commands)".green().bold());

    let mut should_read_input = true;

    loop {
        if should_read_input {
            let readline = rl.readline(&format!("{}", ">> ".bold().blue()));
            match readline {
                Ok(line) => {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    rl.add_history_entry(line)?;
                    
                    if line == "/exit" || line == "/quit" {
                        break;
                    }

                    if line == "/clear" || line == "/reset" {
                        messages.clear();
                        println!("{}", "Context cleared.".yellow());
                        continue;
                    }

                    if line == "/tools" {
                        println!("{}", "Available tools:".bold().underline());
                        for tool in get_tools() {
                            println!("  {} - {}", tool.function.name.cyan().bold(), tool.function.description);
                        }
                        continue;
                    }

                    if line == "/help" {
                        println!("{}", "Available commands:".bold().underline());
                        println!("  {}    - Exit the application", "/exit or /quit".green());
                        println!("  {}   - Clear the conversation context", "/clear or /reset".green());
                        println!("  {}       - List available tools", "/tools".green());
                        println!("  {}        - Show this help message", "/help".green());
                        continue;
                    }

                    messages.push(Message {
                        role: "user".to_string(),
                        content: Some(line.to_string()),
                        tool_calls: None,
                        tool_call_id: None,
                    });
                },
                Err(ReadlineError::Interrupted) => {
                    println!("{}", "CTRL-C".red());
                    break;
                },
                Err(ReadlineError::Eof) => {
                    println!("{}", "CTRL-D".red());
                    break;
                },
                Err(err) => {
                    println!("{} {:?}", "Error:".red().bold(), err);
                    break;
                }
            }
        }
        should_read_input = true; // Default to true for next iteration

        let request_body = ChatRequest {
            model: model.clone(),
            messages: messages.clone(),
            stream: true,
            tools: Some(get_tools()),
        };

        let res = client.post(&api_url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await;

        match res {
            Ok(response) => {
                if response.status().is_success() {
                    print!("{}", "AI: ".blue().bold());
                    std::io::stdout().flush()?;

                    let mut stream = response.bytes_stream();
                    let mut full_content = String::new();
                    let mut buffer = Vec::new();
                    let mut is_thinking = false;
                    let mut tool_calls_buffer: Vec<ToolCall> = Vec::new();

                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(chunk) => {
                                buffer.extend_from_slice(&chunk);

                                while let Some(pos) = buffer.iter().position(|&b| b == b'\n') {
                                    let line_bytes = buffer.drain(..=pos).collect::<Vec<u8>>();
                                    let line = String::from_utf8_lossy(&line_bytes).trim().to_string();

                                    if line.starts_with("data: ") {
                                        let data = &line["data: ".len()..];
                                        if data == "[DONE]" {
                                            break;
                                        }

                                        if let Ok(chunk_json) = serde_json::from_str::<ChatCompletionChunk>(data) {
                                            if let Some(choice) = chunk_json.choices.first() {
                                                if let Some(reasoning) = &choice.delta.reasoning_content {
                                                    if !reasoning.is_empty() {
                                                        if !is_thinking {
                                                            print!("\n{}\n", "<think>".purple().italic());
                                                            is_thinking = true;
                                                        }
                                                        print!("{}", reasoning.purple().italic());
                                                        std::io::stdout().flush()?;
                                                    }
                                                }
                                                
                                                if let Some(content) = &choice.delta.content {
                                                    if !content.is_empty() {
                                                        if is_thinking {
                                                            print!("\n{}\n", "</think>".purple().italic());
                                                            is_thinking = false;
                                                        }
                                                        print!("{}", content);
                                                        std::io::stdout().flush()?;
                                                        full_content.push_str(content);
                                                    }
                                                }

                                                if let Some(delta_tool_calls) = &choice.delta.tool_calls {
                                                    for delta_tool_call in delta_tool_calls {
                                                        let index = delta_tool_call.index as usize;
                                                        if index >= tool_calls_buffer.len() {
                                                            tool_calls_buffer.push(ToolCall {
                                                                id: String::new(),
                                                                r#type: String::new(),
                                                                function: FunctionCall {
                                                                    name: String::new(),
                                                                    arguments: String::new(),
                                                                },
                                                            });
                                                        }
                                                        
                                                        if let Some(id) = &delta_tool_call.id {
                                                            tool_calls_buffer[index].id.push_str(id);
                                                        }
                                                        if let Some(t) = &delta_tool_call.r#type {
                                                            tool_calls_buffer[index].r#type.push_str(t);
                                                        }
                                                        if let Some(function) = &delta_tool_call.function {
                                                            if let Some(name) = &function.name {
                                                                tool_calls_buffer[index].function.name.push_str(name);
                                                            }
                                                            if let Some(args) = &function.arguments {
                                                                tool_calls_buffer[index].function.arguments.push_str(args);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                println!("\n{} {}", "Error reading stream:".red().bold(), e);
                                break;
                            }
                        }
                    }
                    if is_thinking {
                        print!("\n{}\n", "</think>".purple().italic());
                    }
                    println!(); // Newline at the end

                    if !tool_calls_buffer.is_empty() {
                        messages.push(Message {
                            role: "assistant".to_string(),
                            content: if full_content.is_empty() { None } else { Some(full_content.clone()) },
                            tool_calls: Some(tool_calls_buffer.clone()),
                            tool_call_id: None,
                        });

                        for tool_call in tool_calls_buffer {
                            println!("{} {}({})", "Tool Request:".yellow().bold(), tool_call.function.name.cyan(), tool_call.function.arguments.cyan());
                            print!("{}", "Execute this tool? [y/N]: ".yellow());
                            std::io::stdout().flush()?;
                            
                            let mut confirmation = String::new();
                            std::io::stdin().read_line(&mut confirmation)?;
                            
                            let result_content = if confirmation.trim().eq_ignore_ascii_case("y") {
                                match tool_call.function.name.as_str() {
                                    "read_file" => {
                                        if let Ok(args) = serde_json::from_str::<serde_json::Value>(&tool_call.function.arguments) {
                                            if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                                                match std::fs::read_to_string(path) {
                                                    Ok(content) => content,
                                                    Err(e) => format!("Error reading file: {}", e),
                                                }
                                            } else {
                                                "Error: Missing 'path' argument".to_string()
                                            }
                                        } else {
                                            "Error: Invalid JSON arguments".to_string()
                                        }
                                    },
                                    "write_file" => {
                                        if let Ok(args) = serde_json::from_str::<serde_json::Value>(&tool_call.function.arguments) {
                                            let path = args.get("path").and_then(|v| v.as_str());
                                            let content = args.get("content").and_then(|v| v.as_str());
                                            
                                            if let (Some(path), Some(content)) = (path, content) {
                                                match std::fs::write(path, content) {
                                                    Ok(_) => "File written successfully".to_string(),
                                                    Err(e) => format!("Error writing file: {}", e),
                                                }
                                            } else {
                                                "Error: Missing 'path' or 'content' argument".to_string()
                                            }
                                        } else {
                                            "Error: Invalid JSON arguments".to_string()
                                        }
                                    },
                                    _ => format!("Error: Unknown tool '{}'", tool_call.function.name),
                                }
                            } else {
                                "Tool execution cancelled by user".to_string()
                            };

                            println!("{} {}", "Tool Result:".green().bold(), result_content);
                            messages.push(Message {
                                role: "tool".to_string(),
                                content: Some(result_content),
                                tool_calls: None,
                                tool_call_id: Some(tool_call.id),
                            });
                        }
                        should_read_input = false; // Continue loop to send tool results
                    } else {
                        messages.push(Message {
                            role: "assistant".to_string(),
                            content: Some(full_content),
                            tool_calls: None,
                            tool_call_id: None,
                        });
                    }
                } else {
                    println!("{} {}", "Error: Request failed with status".red().bold(), response.status());
                    let text = response.text().await?;
                    println!("Response: {}", text);
                }
            }
            Err(e) => {
                println!("{} {}", "Error:".red().bold(), e);
            }
        }
    }
    rl.save_history("history.txt")?;
    Ok(())
}
