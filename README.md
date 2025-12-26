# Rust AI Chat CLI

A powerful, feature-rich command-line interface for chatting with OpenAI-compatible AI models, built with Rust.

## Features

- 🚀 **Streaming Output**: Real-time response streaming.
- 🧠 **Thinking Models**: Support for reasoning models (like DeepSeek) with `<think>` block visualization.
- 🛠️ **Tool Support**: Built-in tools for file operations (`read_file`, `write_file`) with user confirmation.
- 🎨 **Beautiful UI**: Colored terminal output for better readability.
- ⚙️ **Flexible Config**: Configure via `.env` file or command-line arguments.
- 📝 **History**: Saves command history locally.

## Setup

1.  **Prerequisites**: Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed.
2.  **Build**:
    ```bash
    cargo build --release
    ```

## Configuration

### Environment Variables

1.  Copy the example configuration:
    ```bash
    cp .env.example .env
    ```
2.  Edit `.env` with your API details:
    ```env
    AI_API_URL=https://api.openai.com/v1/chat/completions
    AI_API_KEY=your_api_key_here
    AI_MODEL_ID=gpt-3.5-turbo
    ```

### Command Line Arguments

You can override environment variables using flags:

```bash
cargo run -- --url https://api.deepseek.com/v1/chat/completions --api-key sk-xxx --model deepseek-chat
```

## Usage

Run the application:

```bash
cargo run
```

### Commands

Inside the chat interface, you can use the following commands:

- `/help`: Show available commands.
- `/tools`: List available tools and their descriptions.
- `/clear` / `/reset`: Clear the current conversation context.
- `/exit` / `/quit`: Exit the application.

### Tools & Function Calling

The AI can request to use tools. You will be prompted to confirm execution.

**Available Tools:**
- `read_file`: Read contents of a file.
- `write_file`: Write content to a file.

**Example Interaction:**
```text
>> Create a hello.txt file with "Hello World"
AI: I will create the file for you.
Tool Request: write_file({"content":"Hello World","path":"hello.txt"})
Execute this tool? [y/N]: y
Tool Result: File written successfully
AI: The file hello.txt has been created successfully.
```
