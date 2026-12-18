import re
import sys

DECL = "_doc: Callable[[str], Callable[[Any], Any]]\n\n"

for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    text = re.sub(r"^_DOC_\w+ = \"\"\"", '@_doc("""', text, flags=re.M)
    text = re.sub(r'"""\n(def )', r'""")\n\1', text)
    if "from typing import TypeAlias" in text:
        text = text.replace("from typing import TypeAlias", "from typing import Any, TypeAlias")
    else:
        text = text.replace("from enum import IntEnum\n", "from enum import IntEnum\nfrom typing import Any\n", 1)
    first = text.index('@_doc("""')
    text = text[:first] + DECL + text[first:]
    open(path, "w", encoding="utf-8").write(text)
    print(path, text.count('@_doc("""'))
