"""Does Jack recognise which known task someone means, and say "none" when none fits?

Text only, no pictures. Run from the Jack folder: python experiments/s9_known_task.py
"""
import glob
import json
import subprocess
import time
import urllib.request

ASKED = {
    "blender": [
        ("put a ball in my scene", "Add a new shape"), ("get rid of the cube", "Delete"), ("remove this", "Delete"),
        ("select everything", None), ("hide the cube", None), ("what is a mirror modifier", None),
        ("why is my render black", None), ("add sunlight", "Add sunlight"), ("make it brighter", None),
        ("see what the camera sees", "See what"), ("duplicate the cube", "Copy or"), ("i want two of these", "Copy or"),
        ("make the cube red", "Colour"), ("paint it blue", "Colour"), ("make it twice as big", "Make bigger"),
        ("turn it sideways", "Rotate"), ("lift the cube up a bit", "Move up"), ("slide it to the left", "Move sideways"),
        ("round off the corners", "Round the edges"), ("make it move across the screen", "Animate"),
        ("save a picture of the scene", "Render a picture"), ("save my project", "Save"), ("export as fbx", "Export"),
        ("slice it in half", "Cut in half"), ("unwrap the uvs", None), ("add water", None), ("hello", None),
        ("make a donut with icing", None), ("add a red cube", None), ("rename the cube", None),
        ("change the background color", None), ("glue these two objects together", "Join"),
    ],
    "resolve": [
        ("add a cinematic title", "Add a title"), ("make my video black and white", None), ("put music under the video", None),
        ("fade to black at the end", "Fade"), ("slow motion", "Change the speed"), ("split this clip", "Cut a clip"),
        ("make it louder", "Change the volume"), ("remove the green background", "Green screen"),
        ("save it as an mp4", "Export"), ("remove the noise from the audio", None), ("zoom in on her face", "Zoom"),
        ("it's too shaky", "Steady"), ("undo that", None), ("what does the color page do", None),
        ("add subtitles", None), ("remove the title", None),
    ],
}
QUESTION = 'Someone using {app} says: "{goal}"\n\nTasks:\n- {names}\n\n'
OLD = QUESTION + 'Which task is exactly what they want to do? Say "none of these" if they ask what something is or why, want something else, or want more than that one task.'
NEW = QUESTION + (
    "Fill in, in this order:\n- wish: what they want to end up with, in a few words.\n- task: the task that does that, or \"none of these\".\n"
    "- result: what that task does, in a few words.\n- same: true only if doing that one task gives them all of their wish and nothing else. "
    "False if it does something different, only a part, or if they ask a question instead."
)


def ask(port, prompt, shape):
    body = {"messages": [{"role": "user", "content": prompt}], "temperature": 0, "max_tokens": 200, "presence_penalty": 0,
            "chat_template_kwargs": {"enable_thinking": False},
            "response_format": {"type": "json_schema", "json_schema": {"name": "a", "schema": shape}}}
    request = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"})
    return json.loads(json.load(urllib.request.urlopen(request, timeout=60))["choices"][0]["message"]["content"])


engine = subprocess.Popen(
    [glob.glob("models/engine/*/llama-server.exe")[0], "--model", "models/ai/qwen3.5-9b/model.gguf", "--port", "8931", "--ctx-size", "8192",
     "--parallel", "1", "--threads", "4", "--cache-ram", "0", "--no-warmup", "--no-webui", "--device", "Vulkan1", "--load-mode", "dio"],
    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=0x08000000)
try:
    for _ in range(300):
        try:
            urllib.request.urlopen("http://127.0.0.1:8931/health", timeout=1)
            break
        except OSError:
            time.sleep(0.1)
    for way in ("old", "new"):
        wrong, missed, times = [], [], []
        for app, asked in ASKED.items():
            lines = open(f"src-tauri/guides/{app}.txt", encoding="utf-8").read().splitlines()
            names = [line.split(": ")[0] for line in lines if ": " in line and not line.endswith(".")] + ["none of these"]
            text = {"type": "string", "maxLength": 80}
            shape = {"task": {"enum": names}} if way == "old" else {"wish": text, "task": {"enum": names}, "result": text, "same": {"type": "boolean"}}
            for goal, wanted in asked:
                began = time.time()
                a = ask(8931, (OLD if way == "old" else NEW).format(app=app, goal=goal, names="\n- ".join(names)), {"type": "object", "required": list(shape), "properties": shape})
                times.append(time.time() - began)
                got = a["task"] if a.get("same", True) and a["task"] != "none of these" else None
                if got and not (wanted and got.startswith(wanted)):
                    wrong.append((goal, got))
                elif wanted and not got:
                    missed.append((goal, a["task"]))
        total = sum(map(len, ASKED.values()))
        print(f"{way}: {total - len(wrong) - len(missed)} of {total} right, {sorted(times)[total // 2]:.2f} s each\n  WRONG {wrong}\n  not recognised {missed}")
finally:
    engine.kill()
