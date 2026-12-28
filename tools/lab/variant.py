# Takes one change out of the drawing code again, to find which one stops Windows.
import subprocess, sys, re
v = sys.argv[1]
D = "crates/render/src/"
def old(f): return subprocess.check_output(["git", "show", "5ac5b74:" + D + f]).decode()
def rd(f): return open(D + f, encoding="utf-8", newline="").read().replace("\r\n", "\n")
def wr(f, s): open(D + f, "w", encoding="utf-8", newline="\n").write(s)
def func(s, name):
    i = s.index("fn " + name + "("); j = s.index("\n}\n", i) + 3
    return s[i:j]
def back(f, name):
    s = rd(f); wr(f, s.replace(func(s, name), func(old(f), name)))
FIELDS = "    turns: vec4f,\n    skims: vec4f,\n"
def all_old(f):
    s = old(f)
    if f == "planet.wgsl":
        s = s.replace("    ticks: vec4f,     // x: seconds", FIELDS + "    ticks: vec4f,     // x: seconds", 1)
        assert FIELDS in s
    wr(f, s)
if v == "none": pass
elif v == "all": [all_old(f) for f in ["planet.wgsl", "moons.wgsl", "falling.wgsl", "develop.wgsl"]]
elif v == "strokes": back("planet.wgsl", "water_strokes")
elif v == "develop": all_old("develop.wgsl")
elif v == "whole":
    s = rd("planet.wgsl"); wr("planet.wgsl", s.replace("return vec3f((own + vec3i(g.turns.xyz) * i32(round(1024.0 / wide))) & vec3i(4095));", "return vec3f(own);"))
elif v == "dabs":
    s = rd("planet.wgsl"); f = func(s, "square_in")
    wr("planet.wgsl", s.replace(f, "fn square_in(flat: vec2f, turns: vec2f, wide: f32) -> vec4f {\n    let cell = floor(flat / wide);\n    return vec4f(cell, (cell + 0.5) * wide - flat);\n}\n"))
else: raise SystemExit("no such variant")
print("variant", v)
