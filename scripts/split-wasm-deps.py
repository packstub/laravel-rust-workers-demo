"""Split native-only dependencies of the vendored laravel-rust crates by target.

Each `[dependencies.X]` listed in RULES keeps its original table for native targets
and gets a wasm32 table with a reduced feature list (or none, when RULES says drop).
Idempotent: a crate whose Cargo.toml already has a wasm32 table is skipped.
"""
import glob, re, sys

WASM = "cfg(target_arch = \"wasm32\")"
NATIVE = "cfg(not(target_arch = \"wasm32\"))"

# `fs` builds on wasm32 with `--cfg tokio_unstable` (calls fail at runtime: a Worker has no disk).
TOKIO_OK = {"io-util", "macros", "sync", "time", "rt", "fs"}
RULES = {
    # dep: function(features) -> new features list, or None to drop the dep on wasm
    # `rt` (current-thread) works on wasm32; `rt-multi-thread` does not.
    "tokio": lambda f: sorted({("rt" if x == "rt-multi-thread" else x) for x in f} & TOKIO_OK),
    # Without `tty`, so no crossterm.
    "comfy-table": lambda f: f,
    "axum": lambda f: ("NODEFAULT", sorted(set(f) | {"json", "form", "query", "tracing"})),
}
RULES.update({k: (lambda f: None) for k in sys.argv[1:]})

def sections(text):
    parts = re.split(r"(?m)^(?=\[)", text)
    return parts

for path in sorted(glob.glob("vendor/*/Cargo.toml")):
    text = open(path).read()
    if WASM in text:
        continue
    out = []
    changed = False
    for sec in sections(text):
        m = re.match(r"\[dependencies\.([A-Za-z0-9_-]+)\]\n", sec)
        name = m and m.group(1)
        body = sec[m.end():] if m else ""
        pkg = re.search(r'^package = "([^"]+)"', body, re.M)
        real = pkg.group(1) if pkg else name
        if not m or real not in RULES:
            out.append(sec)
            continue
        changed = True
        out.append(f"[target.'{NATIVE}'.dependencies.{name}]\n{body}")
        feats_m = re.search(r"^features = \[(.*?)\]\n", body, re.M | re.S)
        feats = re.findall(r'"([^"]+)"', feats_m.group(1)) if feats_m else []
        res = RULES[real](feats)
        if res is None:
            continue
        nodefault = False
        if isinstance(res, tuple):
            nodefault, res = True, res[1]
        wbody = body
        new = "features = [" + ", ".join(f'"{x}"' for x in res) + "]\n"
        wbody = wbody.replace(feats_m.group(0), new) if feats_m else new + wbody
        if nodefault:
            wbody = re.sub(r"^default-features = .*\n", "", wbody, flags=re.M)
            wbody = "default-features = false\n" + wbody
        out.append(f"[target.'{WASM}'.dependencies.{name}]\n{wbody}")
    if changed:
        open(path, "w").write("".join(out))
        print("patched", path)
