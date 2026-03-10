import requests
import time
import os

def run_test():
    url = "http://localhost:3000/chat"
    payload = {
        "session_id": "test-v-final",
        "messages": [
            {
                "role": "user",
                "content": [{"type": "text", "data": "任务：写一个 test_final.rs 打印 'Final Win'。必须包含 // Author: SuperAgent 注释。必须运行它并确认输出。"}]
            }
        ],
        "model": "deepseek-v3.2"
    }

    print("Triggering final verification...")
    r = requests.post(url, json=payload, timeout=300)
    print(f"Status: {r.status_code}")
    try:
        data = r.json()
        if "reply" in data:
            print("Reply snippet:", data["reply"][:200], "...")
        else:
            print("No 'reply' in response:", data)
    except Exception as e:
        print("Failed to parse JSON:", e)
        print("Raw response:", r.text)

    # Wait for file
    time.sleep(2)
    if os.path.exists("test_final.rs"):
        print("\n[SUCCESS] test_final.rs was created.")
        with open("test_final.rs", "r", encoding="utf-8") as f:
            content = f.read()
            print("Content preview:")
            print(content)
            if "// Author: SuperAgent" in content:
                print(">>> Rule check: Author comment found!")
            if "Final Win" in content:
                print(">>> Content check: Final Win found!")
    else:
        print("\n[FAILURE] test_final.rs was NOT created.")

if __name__ == "__main__":
    run_test()
