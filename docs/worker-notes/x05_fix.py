import re
import sys

for path in sys.argv[1:]:
    lines = open(path, encoding="utf-8").read().split("\n")
    out = []
    i = 0
    n = 0
    while i < len(lines):
        line = lines[i]
        if line == '"""' and i + 1 < len(lines):
            j = i + 1
            while j < len(lines) and not lines[j].rstrip().endswith('"""'):
                j += 1
            if j + 1 < len(lines) and lines[j + 1].startswith("def "):
                m = re.match(r"def (\w+)", lines[j + 1])
                block = lines[i:j + 1]
                block[0] = "_DOC_" + m.group(1).upper() + ' = """'
                out.extend(block)
                i = j + 1
                n += 1
                continue
        out.append(line)
        i += 1
    open(path, "w", encoding="utf-8").write("\n".join(out))
    print(path, n)
