"""Assemble intermediate builds in target from the input and final sources."""
from pathlib import Path
from shutil import copyfile, copytree
import sys

stage = sys.argv[1]
levels = ["before", "fields", "group", "unfiltered", "msm", "auth", "after"]
level = levels.index(stage)
dest = Path("target") / stage
for crate in ("groth16", "poseidon", "scan"):
    tree = dest / crate / "src"
    copytree(Path("..") / crate / "src", tree, dirs_exist_ok=True)
    modules = []
    if level >= 1:
        modules.append("field")
    if crate == "groth16":
        if level >= 2:
            modules.extend(["g1", "g2"])
        if level == 3:
            # Isolate removal of input filtering in the original window code.
            source = tree / "msm.rs"
            s = source.read_text()
            start = s.index("        let mut active =")
            end = s.index("        let width =", start)
            source.write_text(s[:start] + """        let active: Vec<usize> = (0..bases.len()).collect();
        let ones = Jacobian::identity();
""" + s[end:])
        if level >= 4:
            modules.extend(["msm", "wtns", "zkey", "prove"])
    elif level >= 5:
        modules.append("note")
        if crate == "scan":
            modules.extend(["aes", "digest"])
            if level == 6:
                modules.append("scanner")
    for module in modules:
        f = module + ".rs"
        copyfile(Path(crate) / "src" / f, tree / f)
    if level == 6:
        for f in (Path(crate) / "src").rglob("*.rs"):
            assert f.read_bytes() == (dest / f).read_bytes(), f
