OFFLINE = True
import os, runpy
runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "b.py"), init_globals={"D": D, "OFFLINE": True}, run_name="scenario")
