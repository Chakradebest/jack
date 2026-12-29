"""Does the AI hear every detail of a long wish, and fit a checked plan to it?

It may only swap numbers, add parts and leave parts out, so the exact clicks stay as they were.
Text only. Run from the Jack folder: python experiments/s11_every_detail.py
"""
import glob
import json
import os
import re
import subprocess
import time
import urllib.request

ROOT = "versions/Jack app/models"
KNOB, PLATE = "Make a knob", "Make a flat plate"
# wish, plan, numbers that have to end up in it, words that have to be in an added part, number of parts left out
ASKED = [
    (KNOB, "help me make an EC11 encoder knob", {}, [], 0),
    (KNOB, "I want a knob for a rotary encoder. It should be 30 mm wide and 12 mm high, and please don't round the top edge, I like it sharp.", {"20": "30", "15": "12"}, [], 1),
    (KNOB, "Make me a knob for my encoder, um, about 25 millimetres across, and on the top there should be a small line so that I can see where it points. I print it myself.", {"20": "25"}, ["line"], 0),
    (KNOB, "I want to make a knob for a rotary encoder. It should be about 20mm wide and I want it to feel nice when I turn it. The encoder has a shaft with a flat side, so the hole has to match that. I will print it on my own printer in black plastic. I have never used this program before, so please explain every step slowly.", {}, [], 0),
    (KNOB, "a knob for a potentiometer, 18 mm wide, with grooves around the side for grip, and only make the hole 8 mm deep", {"20": "18", "12": "8"}, ["groove"], 0),
    (KNOB, "i need a knob for my volume control", {}, [], 0),
    (KNOB, "Okay so I have this little amplifier and the old knob broke, so I want a new one for the volume. The shaft is 6 millimetres and has a flat side. The old one was 22 wide I think, and it was quite tall, like 18. Oh and it should have a little dent on top for my finger. And no rounded edge please.", {"20": "22", "15": "18"}, ["dent"], 1),
    (KNOB, "a knob 40 mm wide for a 6 mm shaft with my initials AC on top, and a hole all the way... no, just 10 deep", {"20": "40", "12": "10"}, ["ac"], 0),
    (PLATE, "a flat plate with four holes and rounded corners, and i want the holes to be 5 mm wide", {"3.4": "5"}, ["corner"], 0),
    (PLATE, "I need a plate, 80 by 50 mm and 4 mm thick with four holes for M3 screws in the corners", {"60": "80", "40": "50", "3": "4"}, [], 0),
    (PLATE, "make a plate 100 x 60 mm with four holes for M4 screws, and a 20 mm hole in the middle for a cable. I don't want to export it yet", {"60": "100", "40": "60"}, ["20"], 1),
]
PROMPT = """Someone using {app} said: "{goal}"

This checked plan would "{name}":
Facts: {facts}
{parts}

Listen to everything they said.
- list: every single thing they said about the result, one by one, in their own words: what it is, each size, shape, look, material, use, and what they don't want. Leave out nothing and make nothing up.
Then go through that list in "heard", one entry for each thing:
- said: their own words.
- plan: what the plan does about this, in a few words, or "nothing".
- means: "whole" if it names the whole thing the plan makes. "same" if the plan already does it just so. "remark" if it isn't a shape or a size, such as why, for whom, a material, a feeling, printing, or how to explain it. "number" if they gave another size than the plan. "without" if they don't want something that a part of the plan makes. "missing" if it is a shape, text or change to make, and the plan does nothing about it.
- numbers: for "number", which number of the plan it replaces, and the new one. Otherwise empty.
- part: for "without", the part to leave out. For "missing", the part it comes after. Otherwise 0.
- do: for "missing", the finished thing to make, such as "Add a 5 mm hole through the side", with exact numbers, at most 16 words. Otherwise empty."""
TEXT = {"type": "string", "maxLength": 140}


def numbers_in(parts):
    return [f"{n} in part {i}, {p.split(':')[0]}" for i, p in enumerate(parts, 1) for n in dict.fromkeys(re.findall(r"(?<![\w.])\d+(?:\.\d+)?(?![\w.]*\d)(?!\w)", p))]


def shape(parts):
    swap = {"type": "object", "required": ["instead_of", "new"], "properties": {"instead_of": {"enum": numbers_in(parts)}, "new": {"type": "number"}}}
    fields = {"said": TEXT, "plan": {"type": "string", "maxLength": 80}, "means": {"enum": ["whole", "same", "remark", "number", "without", "missing"]}, "numbers": {"type": "array", "maxItems": 3, "items": swap},
              "part": {"type": "integer", "minimum": 0, "maximum": len(parts)}, "do": TEXT}
    return {"type": "object", "required": ["list", "heard"], "properties": {"list": {"type": "array", "minItems": 1, "maxItems": 14, "items": TEXT}, "heard": {"type": "array", "minItems": 1, "maxItems": 14, "items": {"type": "object", "required": list(fields), "properties": fields}}}}


def ask(prompt, form):
    body = {"messages": [{"role": "user", "content": prompt}], "temperature": 0, "max_tokens": 1500, "chat_template_kwargs": {"enable_thinking": False},
            "response_format": {"type": "json_schema", "json_schema": {"name": "a", "schema": form}}}
    request = urllib.request.Request("http://127.0.0.1:8961/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"})
    began = time.time()
    return json.loads(json.load(urllib.request.urlopen(request, timeout=60))["choices"][0]["message"]["content"]), time.time() - began


engine = subprocess.Popen([glob.glob(f"{ROOT}/engine/*/llama-server.exe")[0], "--model", f"{ROOT}/ai/qwen3.5-9b/model.gguf", "--port", "8961", "--ctx-size", "16384", "--parallel", "1",
                           "--threads", "4", "--cache-ram", "0", "--ctx-checkpoints", "0", "--no-warmup", "--no-webui", "--device", "Vulkan1", "--load-mode", "dio"],
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=0x08000000, env={**os.environ, "GGML_VK_DISABLE_GRAPH_REPLAY": "1"})
try:
    for _ in range(300):
        try:
            urllib.request.urlopen("http://127.0.0.1:8961/health", timeout=1)
            break
        except OSError:
            time.sleep(0.1)
    plans = open("src-tauri/guides/onshape.txt", encoding="utf-8").read().split("\n# ")[1:]
    right = 0
    for name, goal, numbers, extras, left_out in ASKED:
        lines = next(p for p in plans if p.startswith(name)).strip().split("\n")
        parts = [l for l in lines[2:] if not l.endswith(".")]
        said, took = ask(PROMPT.format(app="Onshape", name=lines[0], goal=goal, facts=lines[1], parts="\n".join(f"{i}. {p}" for i, p in enumerate(parts, 1))), shape(parts))
        # What it read in the plan is not what they said.
        words = lambda t: set(re.findall(r"\w+", t.lower()))
        heard = [h for h in said["heard"] if len(words(h["said"]) & words(goal)) >= 0.7 * len(words(h["said"]))]
        got = {(n["instead_of"].split(" ")[0], f"{n['new']:g}") for h in heard if h["means"] == "number" for n in h["numbers"] if re.search(rf"(?<![\w.]){n['new']:g}(?![\d.]*\d)", h["said"])}
        got = {(a, b) for a, b in got if a != b}
        added = [h["do"].lower() for h in heard if h["means"] == "missing"]
        without = {h["part"] for h in heard if h["means"] == "without"}
        ok = set(numbers.items()) == got and all(any(w in a for a in added) for w in extras) and (extras or not added) and len(without) == left_out
        right += bool(ok)
        print("ok   " if ok else "WRONG", f"{took:.1f} s", goal[:70])
        for h in heard:
            print("       ", h["means"], "|", h["said"], "|", h["plan"], "|", [(n["instead_of"], n["new"]) for n in h["numbers"]], h["part"], h["do"])
    print(right, "of", len(ASKED))
finally:
    engine.kill()
