import requests
import json
import time
import os

url = "http://localhost:3000/chat"
payload = {
    "session_id": "test-session-python",
    "messages": [
        {
            "role": "user",
            "content": [
                {
                    "type": "text",
                    "data": "任务：写一个简单的 Rust 脚本 test_rule.rs 来打印 Hello World。要求通过编译并运行成功。注意检查当前项目是否有特定规则（.agent/rules 目录下）。"
                }
            ]
        }
    ],
    "model": "deepseek-v3.2",
    "stream": False
}

print(f"Sending request to {url}...")
try:
    response = requests.post(url, json=payload, timeout=300)
    print(f"Status Code: {response.status_code}")
    if response.status_code == 200:
        print("Success! Reply:")
        print(response.json().get("reply", "No reply field found"))
    else:
        print("Error details:")
        print(response.text)
except Exception as e:
    print(f"Connection failed: {e}")

# 等待一会儿检查文件是否生成
time.sleep(5)
if os.path.exists("test_rule.rs"):
    print("\n--- test_rule.rs 核心内容 ---")
    with open("test_rule.rs", "r", encoding="utf-8") as f:
        print(f.read())
else:
    print("\ntest_rule.rs 未找到，可能是任务还在深度处理中。")
