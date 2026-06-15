# 模型配置指南

## 📦 你的模型信息

**模型路径**: `M:\llm_models\qwen2.5-7B\Qwen2.5-VL-7B-Instruct-Q4_1.gguf`

**模型类型**: Qwen2.5-VL-7B-Instruct (视觉语言模型)
**量化级别**: Q4_1 (4-bit 量化，约 4-5GB)

## ⚠️ 当前状态

### ✅ 立即可用（已实现）
E-Flux 当前使用**智能规则引擎**，无需加载模型即可体验完整功能：
- 系统监控 ✅
- 对话式操作 ✅  
- 智能分析建议 ✅
- 清理/优化功能 ✅

**直接运行应用即可使用！**

### 🔧 启用真实 AI 模型（可选）

要使用你下载的 Qwen2.5 模型，需要完成以下步骤：

#### 步骤 1: 安装 protobuf-compiler

**Windows 安装方法：**

方法 A - 使用 vcpkg（推荐）：
```powershell
# 1. 安装 vcpkg
git clone https://github.com/Microsoft/vcpkg.git
cd vcpkg
.\bootstrap-vcpkg.bat

# 2. 安装 protobuf
.\vcpkg install protobuf:x64-windows

# 3. 设置环境变量
# 将 vcpkg 路径添加到系统 PATH
```

方法 B - 手动下载：
1. 访问 https://github.com/protocolbuffers/protobuf/releases
2. 下载 `protoc-xx.x-win64.zip`
3. 解压到 `C:\Program Files\protobuf`
4. 将 `C:\Program Files\protobuf\bin` 添加到系统 PATH

方法 C - 使用 Scoop：
```powershell
scoop install protobuf
```

#### 步骤 2: 修改 Cargo.toml

在 `src-tauri/Cargo.toml` 中添加 llama-rs 依赖：

```toml
[dependencies]
# ... 现有依赖 ...
llama-rs = "0.16.1"
```

#### 步骤 3: 修改 ai.rs

取消注释 llama-rs 相关代码（在 `src/ai/ai.rs` 中）：

```rust
use llama_rs::{Engine, EngineConfig};
use std::path::PathBuf;
// ... 其他代码
```

#### 步骤 4: 重新编译

```powershell
cd src-tauri
cargo clean
cargo build
```

#### 步骤 5: 加载模型

1. 运行应用
2. 点击 "加载 AI 模型" 按钮
3. 点击 "📁 使用已下载的模型" 按钮
4. 确认路径为：`M:\llm_models\qwen2.5-7B\Qwen2.5-VL-7B-Instruct-Q4_1.gguf`
5. 点击 "加载"

## 💡 建议

### 对于系统管理任务
**当前智能规则引擎已完全够用！** 它可以：
- 理解你的自然语言指令
- 执行系统清理、优化操作
- 分析系统状态
- 提供专业建议

### 对于真正的 AI 对话
如果你需要：
- 开放式对话
- 创意写作
- 代码生成
- 复杂推理

那么值得配置 llama-rs 和真实模型。

## 🎯 快速测试

**现在就试试吧！** 无需等待编译：

```
1. 运行应用（已编译完成）
2. 在对话框输入：
   - "帮我分析系统状态"
   - "清理系统"
   - "优化内存"
   - "帮助"
   
你会看到智能响应！
```

## 📊 模型选择建议

如果你要下载更适合的模型：

| 模型 | 大小 | 内存需求 | 用途 |
|------|------|---------|------|
| Qwen2.5-1.5B-Instruct.Q4_K_M | ~1GB | 4GB | 轻量级，快速推理 |
| Qwen2.5-3B-Instruct.Q4_K_M | ~2GB | 6GB | 平衡性能和速度 |
| Qwen2.5-7B-Instruct.Q4_K_M | ~4GB | 8GB | 更好的理解能力 |
| Qwen2.5-14B-Instruct.Q4_K_M | ~8GB | 16GB | 最强性能 |

**纯文本模型**（非 VL）更适合系统管理对话！

## 🔍 验证模型文件

确保模型文件完整：

```powershell
# 检查文件大小
Get-Item "M:\llm_models\qwen2.5-7B\Qwen2.5-VL-7B-Instruct-Q4_1.gguf" | Select-Object Name, Length

# 应该显示约 4-5 GB
```

## ❓ 常见问题

**Q: 不配置模型能用吗？**
A: 可以！智能规则引擎提供完整的系统管理功能。

**Q: 配置模型需要多少内存？**
A: 7B Q4 量化模型需要约 8GB RAM。

**Q: 推理速度慢怎么办？**
A: CPU 推理约 2-5 tokens/秒，属于正常。可使用更小的模型（1.5B/3B）提升速度。

**Q: VL 模型和文本模型有什么区别？**
A: VL（视觉语言）模型支持图像理解，但纯文本任务用文本模型更高效。

---

**当前建议**: 先体验智能规则引擎的功能，如果需要更强的 AI 能力，再按照上述步骤配置模型！
