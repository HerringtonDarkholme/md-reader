"""Print oracle records. usage: show.py inputs.bin outputs.bin [INDEX...]"""
import sys

ins = open(sys.argv[1], 'rb').read().decode().split('\0')
outs = open(sys.argv[2], 'rb').read().decode().split('\0')
pick = [int(a) for a in sys.argv[3:]] or range(len(ins))
for i in pick:
    fields = outs[i].split('\x1f')
    print(f"=== #{i} input:\n{ins[i]}")
    print("--- raw:")
    print(fields[0])
    if len(fields) > 1:
        for w, f in zip([80, 60, 40, 30], fields[1:]):
            same = "same as raw" if f == fields[0] else ("NONE" if f == "<NONE>" else "differs")
            print(f"--- leaf w{w}: {same}")
