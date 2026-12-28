"""Can the AI plan a whole project, such as a knob in Onshape? At once, or after thinking?

Text only. Run from the Jack folder: python experiments/s10_project_plan.py
"""
import glob
import json
import os
import subprocess
import time
import urllib.request

ROOT = "versions/Jack app/models"
ASKED = [
    ("Onshape", "onshape", "help me make an EC11 encoder knob"),
    ("Onshape", "onshape", "a wall bracket for two M4 screws"),
    ("KiCad", "kicad", "make a small board with an LED and a button"),
    ("Blender", "blender", "make a simple table"),
    ("Blender", "blender", "delete the cube"),
    ("Blender", "blender", "render a red ball on a floor"),
]
PROMPT = """You are planning a job in {app} for a beginner, who will be led through it click by click.

What is known about {app}:
{guide}

They want: "{goal}"

Plan the shortest complete way from nothing to exactly that result.
- facts: the real sizes, values or standards this job needs, from what is known above. Never guess one: if it isn't above and you aren't certain, say what they should measure or decide.
- parts: the stages in order. One real change each, that the result can't do without. A single action is 1 part. Most jobs need 3 to 8. No decoration, no extras they didn't ask for, nothing twice.
  - do: what to make in this stage, with the exact numbers, at most 25 words.
  - see: what is on the screen once it is finished, at most 12 words."""
TEXT = {"type": "string", "maxLength": 220}
SHAPE = {"type": "object", "required": ["facts", "parts"], "properties": {
    "facts": {"type": "string", "maxLength": 400},
    "parts": {"type": "array", "minItems": 1, "maxItems": 12, "items": {"type": "object", "required": ["do", "see"], "properties": {"do": TEXT, "see": TEXT}}}}}


def ask(prompt, budget):
    think = budget > 0
    body = {"messages": [{"role": "user", "content": prompt}], "temperature": 0.6 if think else 0, "top_p": 0.95, "top_k": 20, "max_tokens": 5000, "thinking_budget_tokens": budget,
            "chat_template_kwargs": {"enable_thinking": think}, "response_format": {"type": "json_schema", "json_schema": {"name": "a", "schema": SHAPE}}}
    request = urllib.request.Request("http://127.0.0.1:8961/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"})
    began = time.time()
    reply = json.load(urllib.request.urlopen(request, timeout=100))
    return reply["choices"][0]["message"], reply["usage"]["completion_tokens"], time.time() - began


engine = subprocess.Popen([glob.glob(f"{ROOT}/engine/*/llama-server.exe")[0], "--model", f"{ROOT}/ai/qwen3.5-9b/model.gguf", "--port", "8961", "--ctx-size", "16384", "--parallel", "1",
                           "--threads", "4", "--cache-ram", "0", "--ctx-checkpoints", "0", "--no-warmup", "--no-webui", "--device", "Vulkan1", "--load-mode", "dio"],
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=0x08000000,
    env={**os.environ, "GGML_VK_DISABLE_GRAPH_REPLAY": "1"})
try:
    for _ in range(300):
        try:
            urllib.request.urlopen("http://127.0.0.1:8961/health", timeout=1)
            break
        except OSError:
            time.sleep(0.1)
    for app, guide, goal in ASKED:
        known = open(f"src-tauri/guides/{guide}.txt", encoding="utf-8").read()
        for budget in (0, 700) if "knob" in goal else (0,):
            message, tokens, seconds = ask(PROMPT.format(app=app, goal=goal, guide=known), budget)
            print(f"\n=== {goal} | thinking up to {budget} | {seconds:.1f} s, {tokens} pieces", flush=True)
            try:
                plan = json.loads(message["content"])
            except ValueError:
                print("  no plan:", message["content"][:100], "| thought", len(message.get("reasoning_content") or ""))
                continue
            print(f"facts: {plan['facts']}")
            for i, part in enumerate(plan["parts"], 1):
                print(f"  {i}. {part['do']}  [{part['see']}]", flush=True)
finally:
    engine.kill()
