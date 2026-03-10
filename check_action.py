import requests
import json
import os

url = "http://localhost:3000/chat"
payload = {
    "session_id": "final-test",
    "messages": [
        {
            "role": "user",
            "content": [
                {
                    "type": "text",
                    "data": "任务：写一个 Rust 文件 test_ok.rs 打印 'Rule success'。必须包含头注释 // Author: SuperAgent。必须使用 [ACTION: FILE_WRITE | test_ok.rs | ...] 格式。"
                }
            ]
        }
    ],
    "model": "deepseek-v3.2"
}

r = requests.post(url, json=payload)
print(r.status_code)
print(r.json()["reply"])
