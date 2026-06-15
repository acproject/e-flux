# Tauri API 调试指南

## 🔍 问题现状

```
window.__TAURI__ 存在，但 invoke 方法不存在
```

## 📋 调试步骤

### 步骤 1：打开开发者工具

按 **F12** 打开开发者工具

### 步骤 2：查看完整的 __TAURI__ 对象

在控制台输入：

```javascript
console.log('Full __TAURI__ object:', window.__TAURI__);
console.log('All keys:', Object.keys(window.__TAURI__));
console.log('invoke type:', typeof window.__TAURI__.invoke);
console.log('core:', window.__TAURI__.core);
console.log('All methods:');
for (let key in window.__TAURI__) {
  console.log(`  ${key}:`, typeof window.__TAURI__[key]);
}
```

### 步骤 3：尝试不同的调用方式

```javascript
// 方式 1：直接调用
try {
  window.__TAURI__.invoke('get_system_status').then(console.log);
} catch (e) {
  console.error('方式 1 失败:', e);
}

// 方式 2：通过 core
try {
  if (window.__TAURI__.core) {
    window.__TAURI__.core.invoke('get_system_status').then(console.log);
  }
} catch (e) {
  console.error('方式 2 失败:', e);
}

// 方式 3：检查是否有其他方法名
try {
  console.log('检查 tauri 方法:', window.__TAURI__.tauri);
  if (window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
    window.__TAURI__.tauri.invoke('get_system_status').then(console.log);
  }
} catch (e) {
  console.error('方式 3 失败:', e);
}
```

### 步骤 4：检查 Tauri 版本

```javascript
console.log('Tauri version:', window.__TAURI__.version);
```

## 🔧 根据调试结果修复

### 如果 invoke 在 __TAURI__.tauri 中

修改 `main.js` 第 3 行：

```javascript
invoke = window.__TAURI__.tauri.invoke;
```

### 如果 invoke 在 __TAURI__.core 中

修改 `main.js` 第 3 行：

```javascript
invoke = window.__TAURI__.core.invoke;
```

### 如果是其他路径

请告诉我完整的 `window.__TAURI__` 对象结构，我会帮你修复。

## 📊 预期的 __TAURI__ 结构

Tauri 2 的完整对象应该类似：

```javascript
window.__TAURI__ = {
  invoke: function(...),
  event: {...},
  window: {...},
  shell: {...},
  // ... 其他模块
}
```

或者：

```javascript
window.__TAURI__ = {
  core: {
    invoke: function(...),
    // ...
  },
  // ... 其他模块
}
```

## 🎯 下一步

1. **运行应用**（使用 `FINAL_FIX.bat`）
2. **按 F12** 打开控制台
3. **执行上面的调试代码**
4. **复制输出结果**
5. **告诉我看到了什么**

根据你的输出，我可以精确定位 invoke 方法的位置！
