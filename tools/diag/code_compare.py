"""Do two builds of one source run the same instructions?

A compiler update that changes no code generation still moves data: a string
in the standard library changes length, the static tables after it shift,
and every instruction that addresses them changes its bytes. A byte or
section-hash comparison of the code then reads "different" for code that is
the same (RAR-P74). This compares instructions instead.

Each side is one executable, or a pool directory of them (`nps_build_pool.ps1`
output). A pool's executables must be one image once the linker's own stamps
are zeroed, the header's time stamp and checksum, each debug directory's time
stamp and the CodeView record's PDB GUID and age: PGO builds of one tree are
deterministic, so a pool of distinct images means the build is not. The
first executable of each side is then compared:

1. `.text` is disassembled by the toolchain's `llvm-objdump` in Intel syntax.
2. It is cut into chunks at the function starts `.pdata` lists and at runs of
   `int3` padding, which also separate the leaf functions `.pdata` omits.
3. Each instruction is normalised. A RIP-relative displacement becomes
   `[rip+D]`; a branch or call target inside its chunk becomes its offset
   from the chunk's start and one outside becomes `EXT`; a displacement that
   lands in a data section (a table read through a register holding the
   image base) becomes `R`. Registers, immediates and every other operand
   are kept. A field offset as large as a data section's address (above
   about 670 KB in Rarog's images) would be replaced too, a blind spot no
   engine structure reaches today.
4. The multisets of normalised chunks are compared. Two chunks are also the
   same when one side cut a run of instructions in two places where the other
   cut it once (two functions laid out with no padding between them): the
   instructions are compared in order across the cut.

Equal means every function's instructions are the same and only their
placement differs; the report counts the chunks whose start moved.

  python tools/diag/code_compare.py BASE CAND [--objdump PATH] [--diff FILE]

Exit 0 when the instructions are the same, 1 when they differ, 2 on an input
that cannot be read or a pool that is not one image.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import re
import struct
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

LINE = re.compile(r"^\s*([0-9a-f]+):\s+(.*)$")
RIP = re.compile(r"\[rip ?[+-] ?0x[0-9a-f]+\]")
TARGET = re.compile(r"^(j\w+|call|loop\w*)\s+(0x[0-9a-f]+|[0-9a-f]+)(\s*<[^>]*>)?\s*$")
COMMENT = re.compile(r"\s*#.*$")
DISPLACEMENT = re.compile(r" \+ (0x[0-9a-f]+)\]")
PE32_PLUS = 0x20B
IMAGE_DEBUG_TYPE_CODEVIEW = 2
RSDS = 0x53445352


class InputError(Exception):
    """An executable that cannot be read, or a pool that is not one image."""


@dataclass(frozen=True)
class Section:
    name: str
    rva: int
    virtual_size: int
    raw_offset: int
    raw_size: int


@dataclass(frozen=True)
class Image:
    image_base: int
    sections: tuple[Section, ...]
    function_starts: tuple[int, ...]

    def data_ranges(self) -> tuple[tuple[int, int], ...]:
        """RVA ranges of every section other than the code."""
        return tuple((s.rva, s.rva + s.virtual_size) for s in self.sections if s.name != ".text")


def parse_pe(data: bytes, what: str = "image") -> Image:
    """The section table, the image base and the `.pdata` function starts."""
    if data[:2] != b"MZ":
        raise InputError(f"{what}: no MZ header")
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise InputError(f"{what}: no PE signature")
    count = struct.unpack_from("<H", data, pe + 6)[0]
    optional_size = struct.unpack_from("<H", data, pe + 20)[0]
    optional = pe + 24
    if struct.unpack_from("<H", data, optional)[0] != PE32_PLUS:
        raise InputError(f"{what}: not PE32+")
    image_base = struct.unpack_from("<Q", data, optional + 24)[0]
    table = optional + optional_size
    sections = []
    for index in range(count):
        at = table + 40 * index
        name = data[at:at + 8].rstrip(b"\0").decode("ascii", "replace")
        virtual_size, rva, raw_size, raw_offset = struct.unpack_from("<IIII", data, at + 8)
        sections.append(Section(name, rva, virtual_size, raw_offset, raw_size))
    starts: list[int] = []
    for section in sections:
        if section.name == ".pdata":
            body = section_bytes(data, section)
            # An all-zero entry is padding: RVA 0 is the header, never a function.
            starts = [image_base + begin for at in range(0, len(body) - 11, 12)
                      if (begin := struct.unpack_from("<I", body, at)[0])]
    if not any(s.name == ".text" for s in sections):
        raise InputError(f"{what}: no .text section")
    return Image(image_base, tuple(sections), tuple(sorted(set(starts))))


def section_bytes(data: bytes, section: Section) -> bytes:
    size = min(section.virtual_size, section.raw_size) if section.virtual_size else section.raw_size
    return data[section.raw_offset:section.raw_offset + size]


def stamp_free_hash(data: bytes, what: str = "image") -> str:
    """SHA-256 of a PE32+ image with the link's own stamps zeroed; the same
    fields `nps_build_pool.ps1`'s `Get-PeContentHash` zeroes."""
    image = bytearray(data)
    pe = struct.unpack_from("<I", image, 0x3C)[0]
    if image[pe:pe + 4] != b"PE\0\0":
        raise InputError(f"{what}: no PE signature")
    image[pe + 8:pe + 12] = bytes(4)                    # TimeDateStamp
    optional = pe + 24
    if struct.unpack_from("<H", image, optional)[0] != PE32_PLUS:
        raise InputError(f"{what}: not PE32+")
    image[optional + 64:optional + 68] = bytes(4)        # CheckSum
    debug_rva, debug_size = struct.unpack_from("<II", image, optional + 112 + 6 * 8)
    if debug_rva:
        sections = parse_pe(bytes(image), what).sections
        directory = file_offset(sections, debug_rva, what)
        for entry in range(debug_size // 28):
            at = directory + 28 * entry
            image[at + 4:at + 8] = bytes(4)              # the entry's TimeDateStamp
            if struct.unpack_from("<I", image, at + 12)[0] == IMAGE_DEBUG_TYPE_CODEVIEW:
                record = struct.unpack_from("<I", image, at + 24)[0]
                if struct.unpack_from("<I", image, record)[0] == RSDS:
                    image[record + 4:record + 24] = bytes(20)   # PDB GUID and age
    return hashlib.sha256(image).hexdigest()


def file_offset(sections: tuple[Section, ...], rva: int, what: str) -> int:
    for section in sections:
        if section.rva <= rva < section.rva + max(section.virtual_size, section.raw_size):
            return section.raw_offset + rva - section.rva
    raise InputError(f"{what}: RVA {rva:#x} lies in no section")


def parse_disassembly(text: str) -> list[tuple[int, str]]:
    """(address, instruction) pairs from `llvm-objdump -d --no-show-raw-insn`."""
    out = []
    for line in text.splitlines():
        match = LINE.match(line)
        if match:
            out.append((int(match.group(1), 16), COMMENT.sub("", match.group(2)).strip()))
    if any("(%rip)" in insn for _, insn in out):
        raise InputError("AT&T syntax: the normalisation reads Intel syntax")
    return out


def chunks(instructions: list[tuple[int, str]], starts: tuple[int, ...]) -> list[list[tuple[int, str]]]:
    """Cut at each function start and at each run of `int3` padding."""
    starting = set(starts)
    cut: list[list[tuple[int, str]]] = [[]]
    for address, insn in instructions:
        if insn == "int3":
            if cut[-1]:
                cut.append([])
            continue
        if address in starting and cut[-1]:
            cut.append([])
        cut[-1].append((address, insn))
    return [chunk for chunk in cut if chunk]


def normalise(insn: str, low: int, high: int, data_ranges: tuple[tuple[int, int], ...]) -> str:
    """One instruction with its addresses replaced as the module says."""
    insn = RIP.sub("[rip+D]", insn)

    def displacement(match: re.Match[str]) -> str:
        value = int(match.group(1), 16)
        inside = any(lo <= value < hi for lo, hi in data_ranges)
        return " + R]" if inside else match.group(0)

    insn = DISPLACEMENT.sub(displacement, insn)
    target = TARGET.match(insn)
    if target:
        address = int(target.group(2), 16)
        where = f"+{address - low:#x}" if low <= address <= high else "EXT"
        insn = f"{target.group(1)} {where}"
    return insn


def normalised_chunks(instructions: list[tuple[int, str]], image: Image) -> list[tuple[int, tuple[str, ...]]]:
    """(start address, normalised instructions) for every chunk, in address order."""
    ranges = image.data_ranges()
    out = []
    for chunk in chunks(instructions, image.function_starts):
        low, high = chunk[0][0], chunk[-1][0]
        body = tuple(normalise(insn, low, high, ranges) for _, insn in chunk)
        out.append((low - image.image_base, body))
    return out


def merge_split_runs(only_a: Counter, only_b: Counter) -> tuple[Counter, Counter]:
    """Remove pairs where one side's chunk is two of the other side's chunks
    joined in order (functions laid out with no padding between them)."""
    only_a, only_b = Counter(only_a), Counter(only_b)
    for side, other in ((only_a, only_b), (only_b, only_a)):
        for whole in list(side):
            if side[whole] == 0:
                continue
            for first in list(other):
                if other[first] == 0 or len(first) >= len(whole) or whole[:len(first)] != first:
                    continue
                rest = whole[len(first):]
                if other[rest] > (1 if rest == first else 0):
                    side[whole] -= 1
                    other[first] -= 1
                    other[rest] -= 1
                    break
    return +only_a, +only_b


@dataclass
class Comparison:
    chunks_a: int
    chunks_b: int
    instructions_a: int
    instructions_b: int
    only_a: Counter
    only_b: Counter
    moved: int
    starts: int

    @property
    def same(self) -> bool:
        return not self.only_a and not self.only_b


def compare(chunks_a: list[tuple[int, tuple[str, ...]]], chunks_b: list[tuple[int, tuple[str, ...]]]) -> Comparison:
    bodies_a = Counter(body for _, body in chunks_a)
    bodies_b = Counter(body for _, body in chunks_b)
    only_a, only_b = merge_split_runs(bodies_a - bodies_b, bodies_b - bodies_a)
    starts_a = {start for start, _ in chunks_a}
    starts_b = {start for start, _ in chunks_b}
    return Comparison(
        chunks_a=len(chunks_a), chunks_b=len(chunks_b),
        instructions_a=sum(len(body) for _, body in chunks_a),
        instructions_b=sum(len(body) for _, body in chunks_b),
        only_a=only_a, only_b=only_b,
        moved=len(starts_a ^ starts_b), starts=len(starts_a | starts_b))


def default_objdump() -> Path:
    """The pinned toolchain's own `llvm-objdump` (component `llvm-tools`)."""
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    host = next(line.split(": ", 1)[1] for line in subprocess.run(
        ["rustc", "-vV"], capture_output=True, text=True, check=True).stdout.splitlines()
        if line.startswith("host: "))
    name = "llvm-objdump.exe" if sys.platform == "win32" else "llvm-objdump"
    path = Path(sysroot) / "lib" / "rustlib" / host / "bin" / name
    if not path.is_file():
        raise InputError(f"no {path}: install the toolchain's llvm-tools component")
    return path


def side(path: Path) -> tuple[Path, int]:
    """The executable to compare, and how many identical images stand behind it."""
    if path.is_file():
        return path, 1
    executables = sorted(path.glob("*.exe")) if path.is_dir() else []
    if not executables:
        raise InputError(f"{path}: not an executable or a directory holding one")
    hashes = {exe: stamp_free_hash(exe.read_bytes(), str(exe)) for exe in executables}
    distinct = sorted(set(hashes.values()))
    if len(distinct) != 1:
        listing = ", ".join(f"{exe.name} {digest[:16]}" for exe, digest in hashes.items())
        raise InputError(f"{path}: {len(distinct)} distinct images ({listing}); the build is not deterministic")
    return executables[0], len(executables)


def disassemble(objdump: Path, exe: Path) -> list[tuple[int, str]]:
    text = subprocess.run([str(objdump), "-d", "-M", "intel", "--no-show-raw-insn", "-j", ".text", str(exe)],
                          capture_output=True, text=True, check=True).stdout
    instructions = parse_disassembly(text)
    if len(instructions) < 1000:
        raise InputError(f"{exe}: only {len(instructions)} instructions disassembled")
    return instructions


def write_diff(path: Path, result: Comparison) -> None:
    rest_b = list(result.only_b.elements())
    with path.open("w", encoding="utf-8", newline="\n") as out:
        for number, body_a in enumerate(result.only_a.elements()):
            body_b = max(rest_b, key=lambda b: difflib.SequenceMatcher(None, body_a, b).ratio(), default=())
            if body_b:
                rest_b.remove(body_b)
            out.write(f"=== chunk {number}: base {len(body_a)} instructions, candidate {len(body_b)}\n")
            out.writelines(line + "\n" for line in difflib.unified_diff(body_a, body_b, "base", "candidate", n=2, lineterm=""))
        for body_b in rest_b:
            out.write(f"=== candidate only: {len(body_b)} instructions\n")
            out.writelines(f"+{insn}\n" for insn in body_b)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("base", type=Path)
    parser.add_argument("cand", type=Path)
    parser.add_argument("--objdump", type=Path, help="llvm-objdump; default: the pinned toolchain's")
    parser.add_argument("--diff", type=Path, help="write the differing chunks, paired, to this file")
    args = parser.parse_args(argv)
    try:
        objdump = args.objdump or default_objdump()
        images = []
        for label, path in (("base", args.base), ("candidate", args.cand)):
            exe, copies = side(path)
            image = parse_pe(exe.read_bytes(), str(exe))
            images.append(normalised_chunks(disassemble(objdump, exe), image))
            print(f"{label}: {exe} ({copies} identical image{'s' if copies > 1 else ''})")
    except (InputError, subprocess.CalledProcessError, OSError) as error:
        print(f"error: {error}")
        return 2
    result = compare(*images)
    print(f"chunks {result.chunks_a} and {result.chunks_b}, instructions {result.instructions_a} and {result.instructions_b}")
    print(f"chunks only in base {sum(result.only_a.values())}, only in candidate {sum(result.only_b.values())}")
    print(f"chunk starts moved {result.moved} of {result.starts}")
    if args.diff:
        write_diff(args.diff, result)
    print("SAME INSTRUCTIONS: only placement differs" if result.same else "DIFFERENT INSTRUCTIONS")
    return 0 if result.same else 1


if __name__ == "__main__":
    sys.exit(main())
