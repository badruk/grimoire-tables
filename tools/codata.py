#!/usr/bin/env python3
"""Check data/constants.toml against NIST's allascii.txt.

Usage: codata.py check <allascii.txt> <constants.toml>
"""
import re
import sys
import tomllib


def parse_nist(path):
    rows = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            parts = re.split(r"\s{2,}", line.strip())
            if len(parts) >= 3 and re.match(r"^[-\d]", parts[1].replace(" ", "")[:1] or "x"):
                rows[parts[0]] = (parts[1], parts[2])
    return rows


def check(nist_path, toml_path):
    nist = parse_nist(nist_path)
    with open(toml_path, "rb") as f:
        consts = tomllib.load(f)["constant"]
    bad = 0
    for c in consts:
        cid = c["id"]
        if c["nist"] not in nist:
            print(f"{cid}: NIST quantity {c['nist']!r} not found")
            bad += 1
            continue
        raw_v, raw_u = nist[c["nist"]]
        exact = raw_u == "(exact)"
        want = {
            "value": raw_v.replace("...", "").replace(" ", ""),
            "uncertainty": "" if exact else raw_u.replace(" ", ""),
            "exact": exact,
            "truncated": "..." in raw_v,
        }
        for k, w in want.items():
            if c[k] != w:
                print(f"{cid}: {k} is {c[k]!r}, NIST says {w!r}")
                bad += 1
    if bad:
        print(f"{bad} mismatch(es)")
        return 1
    print(f"{len(consts)} constants match CODATA 2022")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] != "check":
        sys.exit(__doc__)
    sys.exit(check(sys.argv[2], sys.argv[3]))
