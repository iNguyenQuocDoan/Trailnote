# Presses a button of a GTK dialog through the accessibility bus: press.py PID NAME SECONDS
import sys, time, gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi
pid, name, wait = int(sys.argv[1]), sys.argv[2], float(sys.argv[3])
def walk(n, depth=0):
    if n is None or depth > 12: return
    yield n
    if n.get_role_name() in ("document web", "internal frame"): return
    for i in range(n.get_child_count()): yield from walk(n.get_child_at_index(i), depth + 1)
end = time.time() + wait
seen = []
while time.time() < end:
    desk = Atspi.get_desktop(0)
    for i in range(desk.get_child_count()):
        app = desk.get_child_at_index(i)
        try:
            if app is None or app.get_process_id() != pid: continue
            for j in range(app.get_child_count()):
                top = app.get_child_at_index(j)
                if top.get_role_name() not in ("dialog", "alert"): continue
                nodes = list(walk(top))
                seen = [f"{n.get_role_name()}:{n.get_name()}" for n in nodes if n.get_name()]
                for n in nodes:
                    if n.get_role_name() in ("push button", "button") and n.get_name().replace("_", "") == name:
                        time.sleep(0.3); n.get_action_iface().do_action(0)
                        print("pressed " + " | ".join(seen)); sys.exit()
        except Exception as e: seen = [repr(e)]
    time.sleep(0.1)
print("nobutton " + " | ".join(seen) if seen else "none")
