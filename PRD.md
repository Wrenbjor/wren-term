# Wren_Term — PRD

## Vision

A Rust-based, cross-platform, AI-first terminal emulator inspired by Warp. Unlike traditional terminals (tmux, Wezterm, Alacritty) that bolt on AI features, Wren_Term is built around AI interaction from the ground up.

## Core Features

### 1. Main Terminal View
- Full terminal emulation (VT100/ANSI) with proper scrollback
- PTY-backed subprocess execution
- GPU-accelerated rendering via wgpu
- Syntax-aware output display

### 2. Sidebar Chat (AI)
- Chat panel with streaming LLM responses
- Chat has direct control over the terminal (sends commands, receives output)
- Rich markdown support in responses
- Message history per session

### 3. Agent Execution Flow
- User types a natural language request
- Agent generates a plan and shows it for approval
- User can approve, edit, or reject the plan
- Agent executes commands and streams output to both terminal and chat
- Fallback mode: execute without approval

### 4. Configuration System
- YAML/TOML config for custom LLM providers
- Support for OpenAI-compatible APIs (OpenAI, Anthropic, Ollama, local LLMs)
- Model selection per session
- Provider-specific settings (temperature, max tokens, etc.)
- Configuration via chat: "add a new model provider"

### 5. Cross-Platform
- Linux (X11 + Wayland)
- macOS
- Windows (WSL2 support)

## Architecture

```
┌─────────────────────────────────────────────┐
│                    UI (egui)                │
├─────────────────────┬───────────────────────┤
│                     │                       │
│  Terminal View      │     Sidebar Chat      │
│  (termwiz +         │     (egui widgets)    │
│   wgpu)             │                       │
│                     │                       │
├─────────────────────┴───────────────────────┤
│           Session Management                │
│           (chat history, agents)            │
├─────────────────────────────────────────────┤
│           LLM Client Layer                  │
│           (OpenAI, Anthropic, Ollama, etc.) │
├─────────────────────────────────────────────┤
│           PTY Executor                      │
│           (tokio-pty-process)               │
└─────────────────────────────────────────────┘
```

## Tech Stack

### Core
- **Language**: Rust 2024 edition
- **UI Framework**: egui 0.34 (immediate mode GUI, used by Zed)
- **Terminal Engine**: termwiz 0.23 (terminal wizardry, used by Helix)
- **Windowing**: winit 0.31 (cross-platform)
- **Graphics**: wgpu 29 (GPU-accelerated, WebGPU-based)
- **Async Runtime**: tokio 1.52
- **PTY**: tokio-pty-process 0.4
- **Text Rendering**: cosmic-text 0.19
- **Fonts**: crossfont
- **Clipboard**: arboard 3.6
- **Config**: serde + toml
- **HTTP Client**: reqwest 0.13
- **Serialization**: serde_json

### LLM Integration
- OpenAI-compatible REST API support
- Streaming responses (Server-Sent Events)
- Local LLM via Ollama integration
- Anthropic API
- Custom provider support via config

### Cross-Platform Targets
- Linux (X11, Wayland)
- macOS (Metal)
- Windows (DirectX/Vulkan)

## Key Design Decisions

1. **egui over iced/ratatui**: egui is faster for interactive desktop apps, used by Zed, has a mature ecosystem. ratatui is great for terminal UIs but egui is better for the hybrid terminal+chat layout.

2. **termwiz over crossterm**: termwiz provides full terminal emulation (VT parsing, input handling, output formatting) in one library. crossterm is more focused on terminal control.

3. **tokio for async**: Industry standard, mature, excellent ecosystem.

4. **Config in TOML**: Simple, human-readable, well-supported in Rust.

## Project Structure

```
Wren_Term/
├── src/
│   ├── main.rs              # Entry point
│   ├── app.rs               # Main app struct, app lifecycle
│   ├── terminal/            # Terminal emulation
│   │   ├── view.rs          # Terminal view rendering
│   │   ├── ptmux.rs         # PTY management
│   │   └── shell.rs         # Shell configuration
│   ├── chat/                # Sidebar chat
│   │   ├── view.rs          # Chat UI
│   │   ├── messages.rs      # Message types
│   │   └── markdown.rs      # Markdown rendering
│   ├── llm/                 # LLM integration
│   │   ├── client.rs        # LLM client
│   │   ├── providers/       # Provider implementations
│   │   │   ├── openai.rs
│   │   │   ├── anthropic.rs
│   │   │   └── ollama.rs
│   │   └── config.rs        # Provider config
│   ├── agent/               # Agent execution
│   │   ├── planner.rs       # Plan generation
│   │   ├── executor.rs      # Command execution
│   │   └── approval.rs      # Approval flow
│   └── config.rs            # App configuration
├── Cargo.toml
├── config/
│   └── wren_term.toml       # Default config
└── PRD.md
```

## Milestones (Not Timelines)
- Alpha: Terminal renders, basic shell interaction
- Beta: Chat panel, streaming responses
- Pre-1.0: Agent execution flow, multi-provider
- 1.0: Cross-platform stable, config system complete
