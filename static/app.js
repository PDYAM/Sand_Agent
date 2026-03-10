/**
 * Sand Agent - Frontend Logic
 */

const API_BASE = "";
let sessions = JSON.parse(localStorage.getItem('sand_agent_sessions') || '[]');
if (sessions.length === 0) {
    const initId = "session_" + Date.now();
    sessions.push({ id: initId, name: "新对话" });
    localStorage.setItem('sand_agent_sessions', JSON.stringify(sessions));
}
let currentSessionId = localStorage.getItem('sand_agent_current_session') || sessions[0].id;
localStorage.setItem('sand_agent_current_session', currentSessionId);
let isStreaming = false;

// DOM Elements
const chatViewport = document.getElementById('chat-messages');
const userInput = document.getElementById('user-input');
const sendBtn = document.getElementById('send-btn');
const agentSelect = document.getElementById('agent-type');
const securityLogs = document.getElementById('security-logs');
const reflexionLogs = document.getElementById('reflexion-logs');
const sessionList = document.getElementById('session-list');
const currentModelBadge = document.getElementById('current-model');

/**
 * Initialize
 */
function init() {
    // Handle intro overlay
    setTimeout(() => {
        const overlay = document.getElementById('intro-overlay');
        if (overlay) {
            overlay.classList.add('hidden');
            setTimeout(() => overlay.remove(), 500);
        }
    }, 1500);

    // Render session list
    renderSessionList();

    // Load chat history
    loadHistory();

    // Event Listeners
    sendBtn.addEventListener('click', handleSendMessage);
    userInput.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            handleSendMessage();
        }
    });

    document.getElementById('new-chat-btn').addEventListener('click', createNewSession);

    // Auto-resize textarea
    userInput.addEventListener('input', function () {
        this.style.height = 'auto';
        this.style.height = (this.scrollHeight) + 'px';
    });

    // Start health check poller
    pollSystemStatus();
    setInterval(pollSystemStatus, 10000);
}

/**
 * Session Management
 */
function createNewSession() {
    currentSessionId = "session_" + Date.now();
    sessions.push({ id: currentSessionId, name: "新对话" });
    localStorage.setItem('sand_agent_sessions', JSON.stringify(sessions));
    localStorage.setItem('sand_agent_current_session', currentSessionId);

    chatViewport.innerHTML = '';
    addMessage('system', '开启新对话');
    saveHistory();

    renderSessionList();
}

function renderSessionList() {
    sessionList.innerHTML = '';
    // Clone and reverse to show newest first
    [...sessions].reverse().forEach(session => {
        const li = document.createElement('li');
        li.className = 'session-item glass' + (session.id === currentSessionId ? ' active' : '');

        const titleSpan = document.createElement('span');
        titleSpan.className = 'session-title';
        titleSpan.innerText = session.name;

        const iconSpan = document.createElement('span');
        iconSpan.className = 'session-icon';
        iconSpan.innerText = '💬 ';

        const editBtn = document.createElement('button');
        editBtn.className = 'edit-session-btn';
        editBtn.innerHTML = '✏️';
        editBtn.title = '修改会话名称';
        editBtn.onclick = (e) => {
            e.stopPropagation();
            const newName = prompt('请输入新对话名称:', session.name);
            if (newName && newName.trim()) {
                session.name = newName.trim();
                localStorage.setItem('sand_agent_sessions', JSON.stringify(sessions));
                renderSessionList();
            }
        };

        const deleteBtn = document.createElement('button');
        deleteBtn.className = 'delete-session-btn';
        deleteBtn.innerHTML = '🗑️';
        deleteBtn.title = '删除会话';
        deleteBtn.onclick = (e) => {
            e.stopPropagation();
            deleteSession(session.id);
        };

        li.appendChild(iconSpan);
        li.appendChild(titleSpan);
        li.appendChild(editBtn);
        li.appendChild(deleteBtn);

        li.onclick = () => switchSession(session.id);
        sessionList.appendChild(li);
    });
}

function switchSession(id) {
    currentSessionId = id;
    localStorage.setItem('sand_agent_current_session', currentSessionId);
    renderSessionList();
    loadHistory();
}

async function deleteSession(id) {
    // Confirm deletion
    if (!confirm('确定要删除这个对话吗？此操作不可恢复。')) {
        return;
    }

    try {
        // Call backend API to delete session
        const response = await fetch(`${API_BASE}/chat/${id}`, {
            method: 'DELETE'
        });

        if (!response.ok) {
            throw new Error('删除会话失败');
        }

        // Remove from sessions array
        sessions = sessions.filter(s => s.id !== id);
        localStorage.setItem('sand_agent_sessions', JSON.stringify(sessions));

        // Remove chat history
        localStorage.removeItem(`sand_agent_chat_history_${id}`);

        // If deleting current session, switch to another
        if (currentSessionId === id) {
            if (sessions.length > 0) {
                currentSessionId = sessions[0].id;
                localStorage.setItem('sand_agent_current_session', currentSessionId);
                loadHistory();
            } else {
                // Create new session if no sessions left
                createNewSession();
            }
        }

        renderSessionList();
        showToast('会话已删除', 'success');
    } catch (error) {
        console.error('Error deleting session:', error);
        showToast('删除失败: ' + error.message, 'error');
    }
}

/**
 * Chat Logic
 */
async function handleSendMessage() {
    const text = userInput.value.trim();
    if (!text || isStreaming) return;

    // UI Reset
    userInput.value = '';
    userInput.style.height = 'auto';
    addMessage('user', text);
    saveHistory();

    // Prepare for streaming
    isStreaming = true;
    const aiMessageDiv = addMessage('ai', '');
    const contentDiv = aiMessageDiv.querySelector('.message-content');
    let accumulatedText = "";

    try {
        const response = await fetch(`${API_BASE}/chat/stream`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                session_id: currentSessionId,
                messages: [{ role: "user", content: [{ type: "text", data: text }] }],
                agent_type: agentSelect.value
            })
        });

        if (!response.ok) {
            const errData = await response.json();
            throw new Error(errData.message || '网络连接故障');
        }

        // Consume SSE Stream
        const reader = response.body.getReader();
        const decoder = new TextDecoder();

        while (true) {
            const { value, done } = await reader.read();
            if (done) break;

            const chunk = decoder.decode(value);
            const lines = chunk.split('\n');

            for (const line of lines) {
                if (line.startsWith('data: ')) {
                    try {
                        const data = JSON.parse(line.slice(6));

                        if (data.type === 'chunk') {
                            accumulatedText += data.content;
                            contentDiv.innerText = accumulatedText;
                            chatViewport.scrollTop = chatViewport.scrollHeight;
                        }
                        else if (data.type === 'error') {
                            addLog('security', `拦截: ${data.error}`, 'critical');
                            contentDiv.innerHTML = `<span style="color: #ff3e3e;">⚠️ ${data.error}</span>`;
                        }
                        else if (data.type === 'done') {
                            isStreaming = false;
                        }
                    } catch (e) {
                        console.error('Error parsing SSE data', e);
                    }
                }
            }
        }
    } catch (error) {
        contentDiv.innerHTML = `<span style="color: #ff3e3e;">❌ 错误: ${error.message}</span>`;
        addLog('security', `请求失败: ${error.message}`, 'warning');
    } finally {
        isStreaming = false;
        saveHistory(); // Save after stream completes or errors
    }
}

/**
 * UI Utilities
 */
function addMessage(role, text) {
    const msgDiv = document.createElement('div');
    msgDiv.className = `message ${role}`;
    msgDiv.innerHTML = `<div class="message-content">${text}</div>`;
    chatViewport.appendChild(msgDiv);
    chatViewport.scrollTop = chatViewport.scrollHeight;
    return msgDiv;
}

function saveHistory() {
    const messages = [];
    document.querySelectorAll('.message').forEach(msg => {
        const role = msg.classList.contains('user') ? 'user' :
            msg.classList.contains('ai') ? 'ai' : 'system';
        const content = msg.querySelector('.message-content').innerHTML;
        messages.push({ role, content });
    });
    localStorage.setItem(`sand_agent_chat_history_${currentSessionId}`, JSON.stringify(messages));
}

function loadHistory() {
    chatViewport.innerHTML = '';
    const historyJSON = localStorage.getItem(`sand_agent_chat_history_${currentSessionId}`);
    if (historyJSON) {
        try {
            const messages = JSON.parse(historyJSON);
            if (messages.length > 0) {
                messages.forEach(msg => {
                    const msgDiv = document.createElement('div');
                    msgDiv.className = `message ${msg.role}`;
                    msgDiv.innerHTML = `<div class="message-content">${msg.content}</div>`;
                    chatViewport.appendChild(msgDiv);
                });
                chatViewport.scrollTop = chatViewport.scrollHeight;
                return;
            }
        } catch (e) {
            console.error('Failed to parse chat history', e);
        }
    }
    // Default message if empty
    addMessage('system', '欢迎来到 Sand Agent。我是您的神经总线，准备好为您编排任务了吗？');
}

function addLog(type, message, level = 'info') {
    const container = type === 'security' ? securityLogs : reflexionLogs;
    const entry = document.createElement('div');
    const time = new Date().toLocaleTimeString();
    entry.className = `log-entry ${level}`;
    entry.innerText = `[${time}] ${message}`;
    container.prepend(entry);
}

async function pollSystemStatus() {
    try {
        const res = await fetch(`${API_BASE}/status`);
        const data = await res.json();
        document.getElementById('cpu-load').innerText = (Math.random() * 20 + 5).toFixed(1) + "%"; // Simulated load
        currentModelBadge.innerText = data.models.default;
    } catch (e) {
        console.warn('Status poll failed');
    }
}

function showToast(message, type = 'info') {
    const toastContainer = document.getElementById('toast-container');
    const toast = document.createElement('div');
    toast.className = `toast toast-${type}`;
    toast.innerText = message;

    toastContainer.appendChild(toast);

    // Auto remove after 3 seconds
    setTimeout(() => {
        toast.classList.add('fade-out');
        setTimeout(() => toast.remove(), 300);
    }, 3000);
}

// Start the app
init();
