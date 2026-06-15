// Wait for Tauri API to be available and use correct invoke path
let invoke;

// Initialize invoke function after Tauri loads
function initTauriApi() {
  console.log('[DEBUG] Checking Tauri API availability...');
  console.log('[DEBUG] window.__TAURI__:', window.__TAURI__);
  console.log('[DEBUG] window.__TAURI__ keys:', window.__TAURI__ ? Object.keys(window.__TAURI__) : 'undefined');
  
  // Tauri 2 uses window.__TAURI__.invoke
  if (window.__TAURI__ && typeof window.__TAURI__.invoke === 'function') {
    invoke = window.__TAURI__.invoke;
    console.log('[DEBUG] Tauri API loaded successfully (window.__TAURI__.invoke)');
    return true;
  } 
  // Alternative: window.__TAURI_INVOKE__
  else if (window.__TAURI_INVOKE__ && typeof window.__TAURI_INVOKE__ === 'function') {
    invoke = window.__TAURI_INVOKE__;
    console.log('[DEBUG] Tauri API loaded (window.__TAURI_INVOKE__)');
    return true;
  } 
  // Alternative: Check if core module exists
  else if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') {
    invoke = window.__TAURI__.core.invoke;
    console.log('[DEBUG] Tauri API loaded (window.__TAURI__.core.invoke)');
    return true;
  }
  else {
    console.error('[DEBUG] Tauri API not available in any known path');
    console.error('[DEBUG] Available paths checked:');
    console.error('  - window.__TAURI__.invoke:', window.__TAURI__?.invoke);
    console.error('  - window.__TAURI_INVOKE__:', window.__TAURI_INVOKE__);
    console.error('  - window.__TAURI__.core.invoke:', window.__TAURI__?.core?.invoke);
    return false;
  }
}

// Wait for Tauri to be ready
window.addEventListener('DOMContentLoaded', () => {
  console.log('[DEBUG] DOMContentLoaded fired');
  // Wait a bit longer for Tauri to inject its API
  setTimeout(() => {
    console.log('[DEBUG] Attempting to initialize Tauri API...');
    if (initTauriApi()) {
      init();
    } else {
      console.error('Failed to initialize Tauri API after timeout');
      console.log('[DEBUG] Retrying in 500ms...');
      setTimeout(() => {
        if (initTauriApi()) {
          init();
        }
      }, 500);
    }
  }, 200);
});
const cpuBar = document.getElementById("cpu-bar");
const cpuValue = document.getElementById("cpu-value");
const memoryBar = document.getElementById("memory-bar");
const memoryValue = document.getElementById("memory-value");
const diskBar = document.getElementById("disk-bar");
const diskValue = document.getElementById("disk-value");
const healthScore = document.getElementById("health-score");
const chatMessages = document.getElementById("chat-messages");
const chatInput = document.getElementById("chat-input");
const btnSend = document.getElementById("btn-send");
const btnRefresh = document.getElementById("btn-refresh");
const btnClean = document.getElementById("btn-clean");
const btnOptimize = document.getElementById("btn-optimize");
const btnLoadModel = document.getElementById("btn-load-model");
const btnClearChat = document.getElementById("btn-clear-chat");
const btnToggleBall = document.getElementById("btn-toggle-ball");
const aiStatusIndicator = document.getElementById("ai-status-indicator");
const modelDialog = document.getElementById("model-dialog");
const modelPathInput = document.getElementById("model-path");
const btnCancel = document.getElementById("btn-cancel");
const btnConfirmLoad = document.getElementById("btn-confirm-load");

// Load system status
async function loadSystemStatus() {
  try {
    console.log('[DEBUG] Loading system status...');
    const status = await invoke("get_system_status");
    console.log('[DEBUG] System status received:', status);
    updateStatusUI(status);
  } catch (error) {
    console.error("Failed to load system status:", error);
    console.error('Error details:', error);
  }
}

// Update status UI
function updateStatusUI(status) {
  console.log('[DEBUG] Updating UI with status:', status);
  
  // CPU
  const cpuUsage = status.cpu_usage || 0;
  console.log('[DEBUG] CPU usage:', cpuUsage);
  cpuBar.style.width = `${cpuUsage}%`;
  cpuValue.textContent = `${cpuUsage.toFixed(1)}%`;
  updateBarColor(cpuBar, cpuUsage);

  // Memory
  const memoryUsage = status.memory_usage || 0;
  console.log('[DEBUG] Memory usage:', memoryUsage);
  memoryBar.style.width = `${memoryUsage}%`;
  memoryValue.textContent = `${memoryUsage.toFixed(1)}%`;
  updateBarColor(memoryBar, memoryUsage);

  // Disk
  const diskUsage = status.disk_usage || 0;
  console.log('[DEBUG] Disk usage:', diskUsage);
  diskBar.style.width = `${diskUsage}%`;
  diskValue.textContent = `${diskUsage}%`;
  updateBarColor(diskBar, diskUsage);

  // Health score
  const health = status.health_score || 0;
  console.log('[DEBUG] Health score:', health);
  healthScore.textContent = health || '--';
  updateScoreColor(healthScore, health);
}

// 更新进度条颜色
function updateBarColor(bar, value) {
  bar.classList.remove("warning", "danger");
  if (value > 90) {
    bar.classList.add("danger");
  } else if (value > 70) {
    bar.classList.add("warning");
  }
}

// 更新评分颜色
function updateScoreColor(element, score) {
  element.classList.remove("warning", "danger");
  if (score < 60) {
    element.classList.add("danger");
  } else if (score < 80) {
    element.classList.add("warning");
  }
}

// 添加聊天消息
function addMessage(content, isUser = false) {
  const messageDiv = document.createElement("div");
  messageDiv.className = `message ${isUser ? "user" : "assistant"}`;
  
  const contentDiv = document.createElement("div");
  contentDiv.className = "message-content";
  contentDiv.innerHTML = formatMessage(content);
  
  messageDiv.appendChild(contentDiv);
  chatMessages.appendChild(messageDiv);
  
  // 滚动到底部
  chatMessages.scrollTop = chatMessages.scrollHeight;
}

// 格式化消息（支持简单 Markdown）
function formatMessage(content) {
  // 换行
  content = content.replace(/\n/g, "<br>");
  // 列表项
  content = content.replace(/• /g, "&bull; ");
  // 加粗
  content = content.replace(/\*\*(.*?)\*\*/g, "<strong>$1</strong>");
  return content;
}

// 显示打字指示器
function showTypingIndicator() {
  const typingDiv = document.createElement("div");
  typingDiv.className = "message assistant";
  typingDiv.id = "typing-indicator";
  
  const contentDiv = document.createElement("div");
  contentDiv.className = "message-content typing-indicator";
  contentDiv.innerHTML = "<span></span><span></span><span></span>";
  
  typingDiv.appendChild(contentDiv);
  chatMessages.appendChild(typingDiv);
  chatMessages.scrollTop = chatMessages.scrollHeight;
}

// 移除打字指示器
function removeTypingIndicator() {
  const indicator = document.getElementById("typing-indicator");
  if (indicator) {
    indicator.remove();
  }
}

// 发送消息
async function sendMessage() {
  const message = chatInput.value.trim();
  if (!message) return;

  // 清空输入框
  chatInput.value = "";
  
  // 显示用户消息
  addMessage(message, true);
  
  // 显示打字指示器
  showTypingIndicator();
  
  try {
    // 调用 AI 对话
    const response = await invoke("ai_chat", { message });
    
    // 移除打字指示器
    removeTypingIndicator();
    
    // 显示 AI 回复
    addMessage(response);
  } catch (error) {
    removeTypingIndicator();
    addMessage(`❌ 错误: ${error}`);
  }
}

// 清理系统
async function cleanSystem() {
  addMessage("🧹 正在清理系统...", true);
  showTypingIndicator();
  
  try {
    const result = await invoke("clean_temp_files");
    removeTypingIndicator();
    addMessage(result);
    // 刷新系统状态
    await loadSystemStatus();
  } catch (error) {
    removeTypingIndicator();
    addMessage(`❌ 清理失败: ${error}`);
  }
}

// 优化内存
async function optimizeMemory() {
  addMessage("⚡ 正在优化内存...", true);
  showTypingIndicator();
  
  try {
    const result = await invoke("optimize_memory");
    removeTypingIndicator();
    addMessage(result);
    // 刷新系统状态
    await loadSystemStatus();
  } catch (error) {
    removeTypingIndicator();
    addMessage(`❌ 优化失败: ${error}`);
  }
}

// 加载 AI 模型
function setModelPath(path) {
  modelPathInput.value = path;
}

async function loadAiModel() {
  const modelPath = modelPathInput.value.trim();
  if (!modelPath) {
    alert("请输入模型路径");
    return;
  }

  try {
    btnConfirmLoad.textContent = "加载中...";
    btnConfirmLoad.disabled = true;
    
    await invoke("load_ai_model", { modelPath });
    
    // 更新 AI 状态
    aiStatusIndicator.textContent = "在线";
    aiStatusIndicator.classList.remove("offline");
    aiStatusIndicator.classList.add("online");
    
    // 关闭对话框
    modelDialog.classList.remove("show");
    modelPathInput.value = "";
    
    addMessage("✅ AI 模型加载成功！现在可以进行智能对话了。");
  } catch (error) {
    alert(`加载失败: ${error}`);
  } finally {
    btnConfirmLoad.textContent = "加载";
    btnConfirmLoad.disabled = false;
  }
}

// 检查 AI 状态
async function checkAiStatus() {
  try {
    const loaded = await invoke("is_ai_loaded");
    if (loaded) {
      aiStatusIndicator.textContent = "在线";
      aiStatusIndicator.classList.remove("offline");
      aiStatusIndicator.classList.add("online");
    }
  } catch (error) {
    console.error("检查 AI 状态失败:", error);
  }
}

// 清空对话历史
async function clearChatHistory() {
  try {
    await invoke("clear_chat_history");
    chatMessages.innerHTML = "";
    addMessage("💬 对话历史已清空。我可以继续为您服务！");
  } catch (error) {
    console.error("清空对话失败:", error);
  }
}

// 切换悬浮球显示/隐藏
let ballVisible = true;
async function toggleBall() {
  try {
    const visible = await invoke("toggle_ball");
    ballVisible = visible;
    btnToggleBall.textContent = visible ? "🔵 隐藏悬浮球" : "🔵 显示悬浮球";
  } catch (error) {
    console.error("切换悬浮球失败:", error);
  }
}

// 事件监听
btnSend.addEventListener("click", sendMessage);
chatInput.addEventListener("keypress", (e) => {
  if (e.key === "Enter") {
    sendMessage();
  }
});

btnRefresh.addEventListener("click", loadSystemStatus);
btnClean.addEventListener("click", cleanSystem);
btnOptimize.addEventListener("click", optimizeMemory);
btnLoadModel.addEventListener("click", () => {
  modelDialog.classList.add("show");
});
btnCancel.addEventListener("click", () => {
  modelDialog.classList.remove("show");
  modelPathInput.value = "";
});
btnConfirmLoad.addEventListener("click", loadAiModel);
btnClearChat.addEventListener("click", clearChatHistory);
btnToggleBall.addEventListener("click", toggleBall);

// 初始化
let refreshInterval = null;

async function init() {
  // 防止重复初始化
  if (refreshInterval) return;
  
  // 加载系统状态
  await loadSystemStatus();
  
  // 检查 AI 状态
  await checkAiStatus();
  
  // 每 5 秒自动刷新系统状态
  refreshInterval = setInterval(loadSystemStatus, 5000);
}

// 页面可见性变化时控制刷新
document.addEventListener('visibilitychange', () => {
  if (document.hidden) {
    if (refreshInterval) {
      clearInterval(refreshInterval);
      refreshInterval = null;
    }
  } else if (invoke) {
    init();
  }
});

// init() is now called in DOMContentLoaded event after Tauri API loads
