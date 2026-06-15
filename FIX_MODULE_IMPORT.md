# E-Flux 前端模块导入问题修复

## 🐛 问题

```
Uncaught TypeError: Failed to resolve module specifier "@tauri-apps/api/core". 
Relative references must start with either "/", "./", or "../".
```

## ✅ 根本原因

Tauri 2 的 Vanilla 项目（没有使用 npm/构建工具）不能直接使用 ES 模块导入：

```javascript
// ❌ 错误 - 浏览器无法解析 npm 模块
import { invoke } from "@tauri-apps/api/core";
```

## 🔧 解决方案

### 修改 1：main.js

使用 Tauri 全局 API：

```javascript
// ✅ 正确 - 使用 window.__TAURI__
const { invoke } = window.__TAURI__;
```

### 修改 2：index.html

移除 `type="module"`：

```html
<!-- ❌ 错误 -->
<script type="module" src="/main.js" defer></script>

<!-- ✅ 正确 -->
<script src="/main.js" defer></script>
```

## 📊 修复后的预期结果

### 控制台输出（F12）

```javascript
[DEBUG] Loading system status...
[DEBUG] System status received: {
  cpu_usage: 23.5,
  memory_usage: 45.2,
  disk_usage: 58,
  health_score: 78
}
[DEBUG] Updating UI with status: {...}
[DEBUG] CPU usage: 23.5
[DEBUG] Memory usage: 45.2
[DEBUG] Disk usage: 58
[DEBUG] Health score: 78
```

### 后端输出（PowerShell/CMD）

```
📊 系统监控数据：
   CPU 使用率: 23.5%
   内存使用: 7.2 GB / 16.0 GB (45.0%)
   磁盘使用率: 58%
   健康评分: 78/100
```

### 界面显示

- ✅ CPU 使用率：真实数值和进度条
- ✅ 内存使用率：真实数值和进度条
- ✅ 磁盘使用率：真实数值和进度条
- ✅ 健康评分：数字（不是 `--`）

## 🚀 立即启动

双击 `FIX_START.bat` 启动修复后的应用

或手动执行：

```powershell
cd d:\workspace\rust_projects\tauri2-app\e-flux\src-tauri
cargo build
cargo run
```

## 🔍 验证步骤

1. **启动应用**（使用 `FIX_START.bat`）
2. **按 F12** 打开开发者工具
3. **点击 Console 标签**
4. **刷新页面**（Ctrl+R）
5. **查看日志** - 应该看到 `[DEBUG]` 输出
6. **查看界面** - 应该显示真实数据

## 📝 修改的文件

| 文件 | 修改内容 | 行号 |
|------|---------|------|
| `src/main.js` | 使用 `window.__TAURI__` | 第 1-2 行 |
| `src/index.html` | 移除 `type="module"` | 第 8 行 |

## ❓ 如果仍有问题

### 情况 1：`window.__TAURI__ is undefined`

**原因**：Tauri 运行时未注入

**检查**：
```javascript
// 在控制台输入
console.log(typeof window.__TAURI__);
// 应该输出 "object"
```

### 情况 2：`invoke is not a function`

**原因**：invoke 方法未定义

**检查**：
```javascript
console.log(typeof window.__TAURI__.invoke);
// 应该输出 "function"
```

### 情况 3：`get_system_status command not found`

**原因**：后端命令未注册

**检查**：
```rust
// 在 lib.rs 中确认
invoke_handler(tauri::generate_handler![
    get_system_status,  // 确保在列表中
    // ...
])
```

## 🎯 总结

**问题**：ES 模块导入在 Vanilla 项目中不可用

**解决**：使用 Tauri 全局 API `window.__TAURI__`

**结果**：前端可以正常调用后端命令，监控数据显示真实值

现在双击 `FIX_START.bat` 启动修复后的应用！🚀
