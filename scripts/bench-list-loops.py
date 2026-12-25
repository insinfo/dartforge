#!/usr/bin/env python3
"""Loops over lists (bench/performance/list_loops.dart), in ns per element.

usage: bench-list-loops.py [--program FILE] [--runs N] [--dart DART] DARTFORGE...

Compiles the program with each `dartforge` given (`compile-native --optimize`)
and with `dart compile exe`, and runs the executables interleaved. The column
`copy` is a copy of the first executable: its ratio is the noise. Each number is
the minimum of the runs. Run it with nothing else on the machine.
"""
import argparse
import os
import pathlib
import shutil
import subprocess
import tempfile

# A program that allocates without end stops here, not at the memory of the machine.
os.environ.setdefault("DARTFORGE_HEAP_MAX_MB", "256")

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dartforge", nargs="+", type=pathlib.Path)
    parser.add_argument("--program", type=pathlib.Path, default=ROOT / "bench/performance/list_loops.dart")
    parser.add_argument("--runs", type=int, default=12)
    parser.add_argument("--rounds", type=int, default=15, help="rounds inside each run")
    parser.add_argument("--dart", default="dart")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        directory = pathlib.Path(directory)
        columns = []
        for k, compiler in enumerate(options.dartforge):
            out = directory / f"dartforge{k}.exe"
            command = [compiler.resolve(), "compile-native", options.program, "--optimize", "-o", out]
            subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
            columns.append((f"dartforge{k}" if k else "dartforge", out))
            if k == 0:
                copy = directory / "copy.exe"
                shutil.copy2(out, copy)
                columns.append(("copy", copy))
        out = directory / "dart.exe"
        command = [options.dart, "compile", "exe", options.program, "-o", out]
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
        columns.append(("dart", out))
        best = {}
        for run in range(options.runs):
            for name, executable in columns if run % 2 == 0 else columns[::-1]:
                text = subprocess.run([executable, str(options.rounds)], check=True, capture_output=True, text=True).stdout
                for line in text.splitlines():
                    loop, value = line.split()
                    times = best.setdefault(loop, {})
                    times[name] = min(float(value), times.get(name, float("inf")))
    names = [name for name, _ in columns]
    print(f"{'loop':14}" + "".join(f"{n:>12}" for n in names) + "   ratio to the first")
    for loop, times in best.items():
        first = times[names[0]]
        ratios = " ".join(f"{times[n] / first:.3f}" for n in names[1:])
        print(f"{loop:14}" + "".join(f"{times[n]:12.4f}" for n in names) + f"   {ratios}")


if __name__ == "__main__":
    main()
