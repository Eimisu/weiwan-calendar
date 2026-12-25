"""Check direct-to-calendar cold launch and month navigation on an emulator."""
import argparse
from pathlib import Path
import subprocess
import time

PACKAGE = "cn.weiwan.calendar"
COMPONENT = PACKAGE + "/android.app.NativeActivity"

parser = argparse.ArgumentParser()
parser.add_argument("serial", help="ADB emulator serial, e.g. emulator-5554")
parser.add_argument("apk", type=Path)
parser.add_argument("--output", type=Path, default=Path("target/launch-check/smoke"))
parser.add_argument("--tap", nargs=2, type=float, metavar=("X", "Y"),
                    default=(0.77, 0.171), help="Previous-month button as screen fractions")
args = parser.parse_args()
if not args.serial.startswith("emulator-"):
    parser.error("Use an Android emulator for this installation test.")
args.output.mkdir(parents=True, exist_ok=True)


def adb(*command, binary=False):
    result = subprocess.run(
        ["adb", "-s", args.serial, *command], check=True,
        stdout=subprocess.PIPE, timeout=90
    ).stdout
    return result if binary else result.decode().strip()


def capture(name):
    activity = adb("shell", "dumpsys", "activity", "activities")
    if not any(COMPONENT in line and "topResumedActivity" in line
               for line in activity.splitlines()):
        raise RuntimeError(f"{name}: calendar lost foreground")
    pid = adb("shell", "pidof", PACKAGE)
    png = adb("exec-out", "screencap", "-p", binary=True)
    if not png.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("Invalid screenshot")
    (args.output / f"{name}.png").write_bytes(png)
    return pid, png


print(adb("install", "--no-incremental", "-r", str(args.apk)))
start = adb("shell", "date '+%m-%d %H:%M:%S.000'")
try:
    print(adb("shell", "am", "start", "-S", "-W", "-n", COMPONENT))
    time.sleep(3)
    pid, calendar = capture("calendar")
    x = round(int.from_bytes(calendar[16:20], "big") * args.tap[0])
    y = round(int.from_bytes(calendar[20:24], "big") * args.tap[1])
    adb("shell", "input", "tap", str(x), str(y))
    time.sleep(2)
    after, navigated = capture("previous-month")
    if after != pid or calendar == navigated:
        raise RuntimeError("Process restarted or screen did not change")
    print(f"Direct cold launch and navigation survived, PID {pid}. Inspect {args.output}")
finally:
    crash = adb("logcat", "-d", "-b", "crash", "-T", start)
    (args.output / "crash.log").write_text(crash)
if PACKAGE in crash:
    raise RuntimeError(f"See {args.output}/crash.log")
