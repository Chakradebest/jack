#!/bin/bash
# Opens the whole Jack on a desktop in memory, asks for a lesson with real keys, and saves
# pictures in /tmp/try. Used by hand inside JackTest, after: test-linux.sh app-build
unset WAYLAND_DISPLAY # so nothing appears on the real screen
cd ~/jack; mkdir -p /tmp/try; rm -f /tmp/try/*
export HOME=$(mktemp -d) LIBGL_ALWAYS_SOFTWARE=1
shot() { import -window root /tmp/try/$1.png; }
python3 tests/practice_app.py < <(sleep 900) > /tmp/try/clicks.txt & sleep 2
src-tauri/target/debug/jack > /tmp/try/jack.txt 2>&1 & sleep 8
xdotool search --name '^Jack$' getwindowgeometry 2>/dev/null | head -8
shot 1-start
W=$(xdotool search --name 'Practice Editor' | head -1); xdotool windowactivate --sync $W; sleep 1
xdotool keydown ctrl keydown alt keydown j; sleep 0.15; xdotool keyup j keyup alt keyup ctrl; sleep 3; shot 2-bar
[ -n "$1" ] || exit 0
xdotool type --delay 25 "$1"; sleep 1; shot 3-typed; xdotool key Return
# The tip of Jack's pointer is its top left corner, in Jack's own orange. The bar at the
# bottom right has one too, so only the practice window is searched.
clicked=0
for i in $(seq 1 ${2:-60}); do
  sleep 3; shot 4-now
  T=$(python3 - <<'P'
import subprocess
raw=subprocess.run(['convert','/tmp/try/4-now.png','-crop','1500x900+201+140','+repage','-depth','8','rgb:-'],capture_output=True).stdout
hits=[(i//3%1500,i//3//1500) for i in range(0,len(raw)-2,3) if abs(raw[i]-255)<4 and abs(raw[i+1]-122)<4 and abs(raw[i+2]-26)<4]
# The pointer is the small solid part: look for a spot with orange close to its lower right.
have=set(hits)
tip=next(((x,y) for x,y in hits if all((x+d,y+d) in have for d in (2,4,6)) and (x+12,y+3) not in have),None)
print(*(tip and (tip[0]+201,tip[1]+140)) or '')
P
)
  if [ -n "$T" ]; then
    clicked=$((clicked+1)); shot 5-step-$clicked; echo "step $clicked: pointer at $T after $((i*3))s"
    xdotool mousemove $T click 1; sleep 2; tail -1 /tmp/try/clicks.txt
    grep -q "goal reached" /tmp/try/clicks.txt && { sleep 6; shot 6-end; echo "LESSON FINISHED"; break; }
    sleep 4
  fi
done
