# E-Flux 快速启动（中文版）

## ⚠️ 重要提示

你看到的 **0% 监控数据是旧版本应用**！

## ✅ 三种启动方法

### 方法 1：PowerShell 手动命令（最可靠）

打开 PowerShell，依次执行：

```powershell
# 1. 进入项目目录
cd d:\workspace\rust_projects\tauri2-app\e-flux

# 2. 关闭旧进程
Get-Process -Name "e-flux" -ErrorAction SilentlyContinue | Stop-Process -Force

# 3. 进入后端目录
cd src-tauri

# 4. 编译应用（需要几分钟）
cargo build

# 5. 启动应用
cargo run
```

### 方法 2：CMD 命令

打开 CMD，依次执行：

```cmd
cd /d d:\workspace\rust_projects\tauri2-app\e-flux\src-tauri
cargo build
cargo run
```

### 方法 3：直接运行编译好的文件

如果之前已经编译成功：

```powershell
cd d:\workspace\rust_projects\tauri2-app\e-flux\src-tauri
.\target\debug\e-flux.exe
```

## 📊 验证成功

### 控制台应该显示：
```
📊 系统监控数据：
   CPU 使用率: 23.5%
   内存使用: 7.2 GB / 16.0 GB (45.0%)
   磁盘使用率: 58%
   健康评分: 78/100
```

### 界面应该显示：
- ✅ CPU 使用率：真实数值（进度条有颜色）
- ✅ 内存使用率：真实数值
- ✅ 磁盘使用率：真实数值
- ✅ 健康评分：数字（不是 --）

## ❌ 如果仍显示 0%

说明运行的是旧版本，需要：

1. **关闭所有窗口**
2. **重新编译运行**：
```powershell
cd d:\workspace\rust_projects\tauri2-app\e-flux\src-tauri
cargo clean
cargo build
cargo run
```

## 💡 提示

- 编译需要 **2-5 分钟**，请耐心等待
- 启动后点击 **"刷新状态"** 按钮
- 或等待 **5 秒** 自动刷新
- 控制台会显示详细的调试日志

---

**现在就试试吧！按照上面的步骤操作。** 🚀
