# Wren_Term — AI-First Terminal Emulator

## Vision

A modern, cross-platform terminal emulator built with Rust, designed from the ground up to be AI-first. Unlike Warp which bolted AI onto an existing terminal, Wren_Term is architected so the AI is a first-class component with deep integration into the terminal workflow.

## Problem

Terminal emulators are excellent at what they do — they're fast, lightweight, and support every terminal protocol. But when AI enters the picture, the current approaches feel bolted-on:

- **Warp**: Good AI chat, but the AI is a separate panel with limited context about what's running in the terminal
- **VSCode Terminal**: Great for developers, but heavy and not a standalone terminal emulator
- **Traditional terminals (iTerm, tmux, etc.)**: No AI integration at all

## Solution

Wren_Term is a full terminal emulator with an integrated AI sidebar that has direct, bidirectional communication with the terminal.

### Key Differentiator

The AI sidebar doesn't just display text — it has direct view and interaction into the terminal. When you say "download this open-source project and build it", the AI doesn't just run a command — it plans, executes, monitors, and reports back in real-time.

## Architecture

### Tech Stack

| Component | Choice | Rationale |
|---|---|---|
| **Terminal engine** | `alacritty_terminal` | Battle-tested, GPU-accelerated, handles VT100/VT220/Unicode, supports all terminal protocols |
| **UI framework** | `egui` | Immediate mode GUI, GPU-rendered, cross-platform, perfect for the sidebar chat |
| **Windowing** | `winit` | Cross-platform window creation (Linux Wayland/X11, macOS, Windows) |
| **Graphics** | `wgpu` | Cross-platform GPU rendering (Vulkan, Metal, DX12, OpenGL) |
| **Async runtime** | `tokio` | Async I/O for LLM API calls, terminal I/O, WebSocket connections |
| **HTTP client** | `reqwest` | HTTP client for LLM APIs, supports streaming |
| **Config** | `serde` + `serde_yaml` | TOML/YAML config for providers, models, and settings |
| **Errors** | `color-eyre` | Beautiful error reporting with source chains |
| **Logging** | `tracing` | Structured logging with span support |
| **Text rendering** | `glyphon` + `fontdue` | Fast 2D text rendering for terminal output |
| **Shell** | `shellexec` | Cross-platform shell spawning |
| **LSP support** | `tower-lsp` | Optional language server protocol support |

### Component Layout

```
┌─────────────────────────────────────────────────────────────────┐
│  Wren_Term                                    [min][max][x]  │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                                                         │   │
│  │  Main Terminal View                                     │   │
│  │                                                         │   │
│  │  ┌──────────────────────────────────────────────────┐  │   │
│  │  │ $ cargo build                                   │  │   │
│  │  │    Compiling project v0.1.0...                  │  │   │
│  │  │     Finished dev [unoptimized + debuginfo]      │  │   │
│  │  │  └─$                                            │  │   │
│  │  └──────────────────────────────────────────────────┘  │   │
│  │                                                         │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  ┌──────────────────────────────────────────────────┐   │   │
│  │  │  🤖 AI Chat                                       │   │   │
│  │  │                                                   │   │   │
│  │  │  User: Set up zabbix and grafana                  │   │   │
│  │  │  AI: I'll do that. Planning...                    │   │   │
│  │  │  1. Install zabbix-server-nginx                   │   │   │
│  │  │  2. Install zabbix-frontend-nginx                 │   │   │
│  │  │  3. Install grafana                               │   │   │
│  │  │                                                   │   │   │
│  │  │  [Confirm] [Edit] [Run]                           │   │   │
│  │  └──────────────────────────────────────────────────┘   │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Feature List

#### Phase 1: Core Terminal + AI Integration
- [ ] Full terminal emulation (VT100, VT220, Unicode, true color)
- [ ] Multi-tab support
- [ ] Multi-line clipboard support
- [ ] GPU-accelerated rendering
- [ ] AI sidebar with chat interface
- [ ] AI can send commands to terminal
- [ ] Terminal output streaming to AI sidebar
- [ ] Configurable AI providers (OpenAI, Anthropic, Google)
- [ ] Local LLM support (Ollama, llama.cpp via API)
- [ ] Custom provider configuration via YAML config

#### Phase 2: AI-First Features
- [ ] Plan/Confirm/Execute workflow in sidebar
- [ ] AI can view terminal state
- [ ] AI can run commands in specific tabs
- [ ] Multi-command execution with progress tracking
- [ ] Terminal-aware AI (understands current working directory, environment)
- [ ] Smart command suggestions based on terminal state

#### Phase 3: Advanced Features
- [ ] Shell integration (fish, bash, zsh, pwsh)
- [ ] Window tiling (split terminal + AI panel)
- [ ] Custom themes and fonts
- [ ] Session persistence (restore terminal state)
- [ ] Command history search
- [ ] AI-powered command generation
- [ ] Plugin system for custom AI providers
- [ ] WebSocket support for remote terminals
- [ ] LSP integration

#### Phase 4: Ecosystem
- [ ] CLI mode (headless AI terminal)
- [ ] Docker support
- [ ] Plugin ecosystem
- [ ] Marketplace for AI providers
- [ ] Mobile support (iOS/Android)
- [ ] Screen reader support

## Configuration

The AI providers are configured via a YAML file:

```yaml
# ~/.config/wren_term/providers.yaml
providers:
  - name: "OpenAI"
    type: "openai"
    api_key: "${OPENAI_API_KEY}"
    models:
      - name: "gpt-4.1"
        max_tokens: 8192
      - name: "gpt-4.1-mini"
        max_tokens: 4096
    default: "gpt-4.1"

  - name: "Anthropic"
    type: "anthropic"
    api_key: "${ANTHROPIC_API_KEY}"
    models:
      - name: "claude-sonnet-4"
        max_tokens: 8192
      - name: "claude-opus-4"
        max_tokens: 8192
    default: "claude-sonnet-4"

  - name: "Local Ollama"
    type: "ollama"
    base_url: "http://localhost:11434"
    models:
      - name: "llama3.2"
        max_tokens: 4096
      - name: "qwen2.5:7b"
        max_tokens: 4096
    default: "llama3.2"

  - name: "Custom API"
    type: "openai-compatible"
    base_url: "https://api.example.com/v1"
    api_key: "${CUSTOM_API_KEY}"
    models:
      - name: "custom-model"
        max_tokens: 8192
    default: "custom-model"
```

## AI Chat Workflow

### Plan/Confirm/Execute

When the AI receives a command (e.g., "set up zabbix and grafana on this system"):

1. **Plan**: AI generates a plan with steps and reasoning
2. **Confirm**: User can see the plan, approve, edit, or reject
3. **Execute**: AI runs the commands with real-time output
4. **Report**: AI shows results and any errors

### Context Awareness

The AI sidebar has access to:
- Current working directory
- Shell type and version
- Environment variables
- Currently running processes
- Terminal state (scroll position, selection, etc.)

### Command Output

When the AI executes commands:
- Output streams to both the terminal AND the sidebar
- The sidebar shows a progress indicator during execution
- Errors are highlighted and explained
- The AI can interpret output and provide natural language summaries

## Development Approach

This is not a traditional "MVP then v1" project. The approach is:

1. **Build the foundation**: Terminal engine + basic UI
2. **Add AI integration**: Chat sidebar with one provider
3. **Iterate**: Add features, refine the UX, add providers
4. **Refine**: Polish, performance, cross-platform testing
5. **Ship**: The project ships when it's good, not when a timeline says it's time

## File Structure

```
Wren_Term/
├── src/
│   ├── main.rs           # Entry point
│   ├── config/           # Configuration management
│   ├── terminal/         # Terminal engine (alacritty_terminal wrapper)
│   ├── ui/               # UI components (egui widgets)
│   ├── ai/               # AI integration (providers, chat, execution)
│   ├── shell/            # Shell spawning and management
│   └── app.rs            # Main application logic
├── Cargo.toml
├── .config/
│   ├── wren_term/
│   │   ├── config.yaml   # Main config
│   │   └── providers.yaml # AI providers
└── PRD.md
```

## Success Criteria

- Runs on Linux (Wayland/X11), macOS (Apple Silicon + Intel), Windows
- Feels like a real terminal emulator (fast, responsive, supports all terminal features)
- AI sidebar is useful, not just a gimmick
- Configuration is simple and extensible
- Local LLMs work as well as cloud models
- Can be used standalone or with AI
- Build from source works on all platforms
- Clean, idiomatic Rust code

## Notes

- The project uses Rust 1.95+ (edition 2024)
- GPU rendering is optional but recommended
- The terminal supports both foreground and background modes
- The AI sidebar can be docked, floated, or hidden
- Keyboard-first navigation with mouse support
- Configurable keybindings
