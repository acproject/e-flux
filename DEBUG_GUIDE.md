# E-Flux 调试指南

## ⚠️ 问题现状

监控数据显示 0%，需要找出根本原因。

## 🔍 调试步骤

### 步骤 1：运行调试版本

双击 `DEBUG.bat` 启动应用

### 步骤 2：打开开发者工具

应用启动后，按 **F12** 打开开发者工具

### 步骤 3：查看控制台日志

在开发者工具中，点击 **Console** 标签页

你应该看到类似这样的输出：

```
[DEBUG] Loading system status...
[DEBUG] System status received: {cpu_usage: 23.5, memory_usage: 45.2, ...}
[DEBUG] Updating UI with status: {...}
[DEBUG] CPU usage: 23.5
[DEBUG] Memory usage: 45.2
[DEBUG] Disk usage: 58
[DEBUG] Health score: 78
```

### 步骤 4：检查后端日志

同时查看 PowerShell/CMD 窗口的后端输出：

```
📊 系统监控数据：
   CPU 使用率: 23.5%
   内存使用: 7.2 GB / 16.0 GB (45.0%)
   磁盘使用率: 58%
   健康评分: 78/100
```

## 📊 诊断结果

### 情况 A：后端没有日志

**原因**：后端代码没有执行

**解决**：
1. 检查是否有编译错误
2. 重新编译：`cargo clean && cargo build`

### 情况 B：后端有日志，但前端没有 [DEBUG]

**原因**：前端没有调用后端命令

**检查**：
1. F12 → Console 标签
2. 是否有错误信息？
3. 是否看到 `[DEBUG] Loading system status...`？

### 情况 C：前端有 [DEBUG]，但数据是 0

**原因**：后端返回了 0 值

**检查后端日志**：
- 看 PowerShell 窗口
- 是否显示 `📊 系统监控数据：`？
- CPU/内存/磁盘的数值是多少？

### 情况 D：前端有错误信息

**常见错误**：

1. `invoke is not defined`
   - Tauri API 没有正确导入
   - 检查 `package.json` 和依赖

2. `get_system_status command not found`
   - 后端命令没有注册
   - 检查 `lib.rs` 中的 `invoke_handler`

3. `Failed to fetch`
   - 后端服务没有启动
   - 重新编译并运行

## 🔧 手动测试命令

### 测试 1：在浏览器控制台手动调用

按 F12 打开控制台，输入：

```javascript
// 测试调用后端命令
window.__TAURI__.invoke('get_system_status').then(result => {
    console.log('Result:', result);
}).catch(err => {
    console.error('Error:', err);
});
```

### 测试 2：检查 Tauri API

```javascript
// 检查 Tauri 是否可用
console.log('Tauri available:', typeof window.__TAURI__ !== 'undefined');
console.log('Invoke available:', typeof window.__TAURI__.invoke === 'function');
```

## 📝 收集调试信息

请提供以下信息以便进一步诊断：

### 1. 后端控制台输出
```
复制 PowerShell/CMD 窗口的所有输出
```

### 2. 前端控制台输出
```
复制浏览器控制台（F12）的所有输出
```

### 3. 网络请求（如果有）
```
F12 → Network 标签
查看是否有失败的请求
```

### 4. 应用版本号
```javascript
// 在控制台输入
console.log('App version:', document.title);
```

## 🎯 快速诊断脚本

创建一个测试页面来手动触发：

在浏览器控制台输入：

```javascript
// 立即加载系统状态
async function test() {
    console.log('Testing...');
    try {
        const result = await window.__TAURI__.invoke('get_system_status');
        console.log('Success:', result);
        alert('Success! Check console for details.');
    } catch (e) {
        console.error('Failed:', e);
        alert('Failed! Check console for details.');
    }
}
test();
```

## ❓ 常见问题

### Q: 按 F12 没反应？
A: Tauri 应用可能需要特殊快捷键，尝试：
- Ctrl+Shift+I
- 在应用菜单中找 "开发者工具"

### Q: 控制台什么都没有？
A: 刷新页面（Ctrl+R），然后查看控制台

### Q: 后端窗口一闪而过？
A: 使用 `DEBUG.bat` 启动，它会保持窗口打开

## 📞 下一步

根据调试结果，确定问题所在：

1. **后端问题** → 检查 Rust 代码和 sysinfo 版本
2. **前端问题** → 检查 JavaScript 和 Tauri API
3. **通信问题** → 检查 Tauri commands 注册

请提供调试日志，我会帮你进一步分析！
