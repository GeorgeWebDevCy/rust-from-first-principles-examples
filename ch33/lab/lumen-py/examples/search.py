"""Searches the lab's library from Python: run it from ch27/lab after `maturin develop`."""

import lumen

index = lumen.Index.from_paths(["library"])
print(f"lumen {lumen.__version__}: {index!r}")

for query in ["fog AND harbour", "lamp OR gulls", "fog AND"]:
    try:
        hits = index.search(query, top=3)
    except ValueError as error:
        print(f"{query!r}: {error}")
        continue
    print(f"{query!r}:")
    for hit in hits:
        print(f"  {hit.score:4.1f}  {hit.path}  ({hit.title})")
