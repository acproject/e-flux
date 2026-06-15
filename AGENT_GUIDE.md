# E-Flux - 智能系统 Agent

🤖 一个基于 Tauri 2 + Rust 的智能系统管理应用，集成离线 AI 助手，通过自然语言对话控制系统。

## ✨ 核心功能

### ✅ 本地 AI（完全离线）
- **Qwen2.5 模型支持**：集成通义千问 2.5 模型，完全离线运行
- **隐私零泄露**：所有 AI 处理在本地完成，数据不离开您的电脑
- **智能对话**：自然语言理解，支持上下文感知对话
- **当前状态**：使用智能规则引擎演示功能，安装 `protobuf-compiler` 后可启用完整 AI 模型

### ✅ 实时监控
- **CPU 监控**：实时显示 CPU 使用率和趋势
- **内存监控**：内存占用可视化，智能预警
- **磁盘监控**：磁盘使用情况追踪
- **健康评分**：综合 CPU 40% + 内存 35% + 磁盘 25% 的智能评分系统

### ✅ 对话式操作
通过自然语言控制系统：
- 🧹 **"清理系统"** - 自动清理临时文件，释放磁盘空间
- ⚡ **"优化内存"** - 智能内存优化建议和执行
- 🔍 **"分析系统状态"** - AI 深度分析系统健康状况
- 💀 **"结束进程 xxx"** - 自然语言终止指定进程
- 💬 **随意对话** - 获取系统管理建议和最佳实践

## 🚀 快速开始

### 前置要求
- Rust 1.70+ 
- Node.js 16+
- Tauri CLI

### 安装和运行

```bash
# 1. 进入项目目录
cd e-flux

# 2. 安装依赖（如果需要）
cd src-tauri
cargo build

# 3. 运行开发版本
cd ..
npm install
npm run tauri dev

# 或者使用 cargo 直接运行
cd src-tauri
cargo run
```

### 构建生产版本

```bash
npm run tauri build
```

## 📖 使用指南

### 1. 系统监控
- 左侧面板实时显示系统状态
- 进度条颜色根据负载自动变化：
  - 🟢 绿色：0-70% 正常
  - 🟡 黄色：70-90% 警告
  - 🔴 红色：90%+ 危险
- 健康评分 0-100 分，越高越好

### 2. AI 对话
在聊天框中输入自然语言指令：

**示例对话：**
```
👤 用户：帮我分析一下系统状态
🤖 AI：📊 系统状态分析：
       CPU 使用率: 45.2%
       内存使用率: 62.8%
       健康评分: 72/100
       
       ⚠️ 系统负载偏高
       建议：
       • 清理不必要的后台进程
       • 释放内存占用

👤 用户：清理系统
🤖 AI：我正在帮您清理系统临时文件...
       ✅ 已清理临时文件，释放了 1.2 GB 空间

👤 用户：优化内存
🤖 AI：内存优化建议：
       1️⃣ 关闭不必要的后台应用
       2️⃣ 清理浏览器标签页
       3️⃣ 重启内存泄漏的程序
```

### 3. 快捷操作
- 🔄 **刷新状态**：手动刷新系统监控数据
- 🧹 **清理系统**：一键清理临时文件
- ⚡ **优化内存**：执行内存优化

### 4. 启用完整 AI 模型（可选）

要启用真正的 Qwen2.5 离线 AI：

1. **安装 protobuf-compiler**：
   ```bash
   # Windows (使用 vcpkg 或手动安装)
   # 下载：https://github.com/protocolbuffers/protobuf/releases
   
   # Linux
   sudo apt install protobuf-compiler
   
   # macOS
   brew install protobuf
   ```

2. **下载 Qwen2.5 GGUF 模型**：
   - 从 HuggingFace 下载 Qwen2.5 GGUF 格式模型
   - 推荐：`Qwen2.5-1.5B-Instruct.Q4_K_M.gguf`（约 1GB）

3. **启用 llama-rs**：
   - 在 `Cargo.toml` 中取消注释 `llama-rs` 依赖
   - 重新编译：`cargo build`

4. **在应用中加载模型**：
   - 点击 "加载 AI 模型" 按钮
   - 输入模型文件路径
   - 开始智能对话！

## 🏗️ 技术架构

```
┌─────────────────────────────────────────┐
│          前端界面 (HTML/JS/CSS)          │
│  ┌───────────┐    ┌──────────────────┐  │
│  │ 系统监控  │    │   AI 对话界面    │  │
│  └───────────┘    └──────────────────┘  │
└─────────────────┬───────────────────────┘
                  │ Tauri Commands
┌─────────────────▼───────────────────────┐
│         Rust 后端 (Tauri 2)              │
│  ┌──────────────────────────────────┐  │
│  │    SystemAgent (协调器)          │  │
│  │  ┌────────────┐  ┌────────────┐ │  │
│  │  │SystemMonitor│  │   AiCore   │ │  │
│  │  │ (系统监控)  │  │ (AI 引擎)  │ │  │
│  │  └────────────┘  └────────────┘ │  │
│  └──────────────────────────────────┘  │
└─────────────────────────────────────────┘
         │                      │
    ┌────▼────┐          ┌─────▼─────┐
    │sysinfo  │          │llama-rs   │
    │(系统API)│          │(AI 推理)  │
    └─────────┘          └───────────┘
```

### 核心模块

- **`agent/agent_core.rs`**: Agent 协调器，整合 AI 和系统监控
- **`system/system_impl.rs`**: 系统监控实现（CPU、内存、磁盘、进程）
- **`system/types.rs`**: 系统数据类型定义
- **`ai/ai.rs`**: AI 核心引擎（支持规则引擎和真实模型）

## 🔧 Tauri Commands API

```javascript
// 获取系统状态
const status = await invoke("get_system_status");

// AI 对话
const response = await invoke("ai_chat", { message: "清理系统" });

// 加载 AI 模型
await invoke("load_ai_model", { modelPath: "/path/to/model.gguf" });

// 检查 AI 状态
const isLoaded = await invoke("is_ai_loaded");

// AI 分析系统
const analysis = await invoke("ai_analyze");

// 清空对话历史
await invoke("clear_chat_history");

// 清理临时文件
const result = await invoke("clean_temp_files");

// 优化内存
const result = await invoke("optimize_memory");
```

## 📊 系统要求

- **操作系统**: Windows 10/11, macOS 10.15+, Linux
- **内存**: 最低 4GB（AI 模型需要额外内存）
- **磁盘**: 500MB 空间（AI 模型需要 1-4GB）
- **CPU**: 支持 AVX2 指令集（AI 推理加速）

## 🎯 未来计划

- [ ] 支持更多 AI 模型（LLaMA、Mistral 等）
- [ ] GPU 加速推理
- [ ] 更多系统操作（启动/停止服务、网络监控等）
- [ ] 自定义 AI 提示词模板
- [ ] 对话历史记录和导出
- [ ] 系统告警和通知
- [ ] 插件系统扩展功能

## 📝 许可证

MIT License

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

---

**💡 提示**: 当前版本使用智能规则引擎演示完整功能。安装 `protobuf-compiler` 并配置 Qwen2.5 模型后，可获得真正的离线 AI 体验！
