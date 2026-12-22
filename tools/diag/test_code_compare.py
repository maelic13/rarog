"""Tests for the instruction comparison: the PE reading, the stamp-free hash,
the disassembly's chunks and normalisation, and the verdict."""

import json
import pathlib
import struct
import sys
import tempfile
import unittest
from collections import Counter

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import code_compare as cc  # noqa: E402

IMAGE_BASE = 0x140000000


def build_pe(code: bytes = b"\x90" * 16, stamp: int = 1, checksum: int = 2, debug_stamp: int = 3,
             guid: bytes = b"\x01" * 16, age: int = 1, starts: tuple[int, ...] = (0x1000, 0x1008)) -> bytes:
    """A minimal PE32+ image: .text, .rdata holding a CodeView debug entry,
    and .pdata listing `starts` as function starts."""
    data = bytearray(0x800)
    data[0:2] = b"MZ"
    pe = 0x80
    struct.pack_into("<I", data, 0x3C, pe)
    data[pe:pe + 4] = b"PE\0\0"
    optional_size = 112 + 16 * 8
    struct.pack_into("<HHIIIHH", data, pe + 4, 0x8664, 3, stamp, 0, 0, optional_size, 0x22)
    optional = pe + 24
    struct.pack_into("<H", data, optional, 0x20B)
    struct.pack_into("<Q", data, optional + 24, IMAGE_BASE)
    struct.pack_into("<I", data, optional + 64, checksum)
    struct.pack_into("<II", data, optional + 112 + 6 * 8, 0x2000, 28)
    table = optional + optional_size
    for index, (name, rva, raw) in enumerate(((b".text", 0x1000, 0x200), (b".rdata", 0x2000, 0x400),
                                              (b".pdata", 0x3000, 0x600))):
        at = table + 40 * index
        data[at:at + 8] = name.ljust(8, b"\0")
        struct.pack_into("<IIII", data, at + 8, 0x200, rva, 0x200, raw)
    data[0x200:0x200 + len(code)] = code
    struct.pack_into("<IIIIIII", data, 0x400, 0, debug_stamp, 0, 2, 24, 0x2040, 0x440)
    data[0x440:0x444] = b"RSDS"
    data[0x444:0x454] = guid
    struct.pack_into("<I", data, 0x454, age)
    for number, start in enumerate(starts):
        struct.pack_into("<III", data, 0x600 + 12 * number, start, start + 8, 0x2100)
    return bytes(data)


class PeReading(unittest.TestCase):
    def test_sections_base_and_function_starts(self):
        image = cc.parse_pe(build_pe())
        self.assertEqual(image.image_base, IMAGE_BASE)
        self.assertEqual([s.name for s in image.sections], [".text", ".rdata", ".pdata"])
        self.assertEqual(image.function_starts, (IMAGE_BASE + 0x1000, IMAGE_BASE + 0x1008))

    def test_data_ranges_leave_out_the_code(self):
        self.assertEqual(cc.parse_pe(build_pe()).data_ranges(), ((0x2000, 0x2200), (0x3000, 0x3200)))

    def test_not_an_image_is_refused(self):
        with self.assertRaises(cc.InputError):
            cc.parse_pe(b"ZZ" + bytes(200))


class StampFreeHash(unittest.TestCase):
    def test_two_links_of_one_code_hash_the_same(self):
        first = build_pe(stamp=1, checksum=2, debug_stamp=3, guid=b"\x01" * 16, age=1)
        second = build_pe(stamp=9, checksum=8, debug_stamp=7, guid=b"\x05" * 16, age=4)
        self.assertNotEqual(first, second)
        self.assertEqual(cc.stamp_free_hash(first), cc.stamp_free_hash(second))

    def test_a_changed_code_byte_hashes_differently(self):
        self.assertNotEqual(cc.stamp_free_hash(build_pe(code=b"\x90" * 16)),
                            cc.stamp_free_hash(build_pe(code=b"\x90" * 15 + b"\xc3")))


def write_pool(pool: pathlib.Path) -> None:
    (pool / "pool.json").write_text(json.dumps({"builds": [{"path": "pext-1.exe"}, {"path": "pext-2.exe"}]}))


def build_elf(code: bytes = b"\x90" * 16, build_id: bytes = b"\x01" * 20, starts: tuple[int, ...] = (0x1000, 0x1008)) -> bytes:
    """A minimal ELF program: .text, .eh_frame_hdr listing `starts`, a build ID and the names."""
    names = b"\0.text\0.eh_frame_hdr\0.note.gnu.build-id\0.shstrtab\0"
    header = cc.EH_FRAME_HDR + struct.pack("<iI", 0, len(starts)) + b"".join(
        struct.pack("<ii", start - 0x2000, 0) for start in starts)
    data, rows = bytearray(64), [(0,) * 6]
    for name, address, body in ((b".text", 0x1000, code), (b".eh_frame_hdr", 0x2000, header),
                                (b".note.gnu.build-id", 0x3000, build_id), (b".shstrtab", 0, names)):
        rows.append((names.index(name), 1, 0, address, len(data), len(body)))
        data += body
    struct.pack_into("<4sBB", data, 0, b"\x7fELF", 2, 1)
    struct.pack_into("<Q", data, 0x28, len(data))
    struct.pack_into("<HHH", data, 0x3A, 64, len(rows), len(rows) - 1)
    return bytes(data) + b"".join(struct.pack("<IIQQQQ24x", *row) for row in rows)


class ElfReading(unittest.TestCase):
    def test_sections_and_function_starts(self):
        image = cc.parse(build_elf())
        self.assertEqual([s.name for s in image.sections if s.name][:2], [".text", ".eh_frame_hdr"])
        self.assertEqual((image.image_base, image.function_starts, image.data_ranges()), (0, (0x1000, 0x1008), ()))

    def test_only_the_build_id_is_a_stamp(self):
        self.assertEqual(cc.stamp_free_hash(build_elf()), cc.stamp_free_hash(build_elf(build_id=b"\x02" * 20)))
        self.assertNotEqual(cc.stamp_free_hash(build_elf()), cc.stamp_free_hash(build_elf(code=b"\xc3" * 16)))

    def test_an_unwind_table_of_another_form_is_refused(self):
        with self.assertRaisesRegex(cc.InputError, "does not read"):
            cc.parse(build_elf().replace(cc.EH_FRAME_HDR, b"\x01\x1b\x03\x00"))


class Pools(unittest.TestCase):
    def test_a_pool_of_one_image_compares_its_first_copy(self):
        with tempfile.TemporaryDirectory() as folder:
            pool = pathlib.Path(folder)
            write_pool(pool)
            (pool / "pext-1.exe").write_bytes(build_pe(stamp=1))
            (pool / "pext-2.exe").write_bytes(build_pe(stamp=2))
            exe, copies = cc.side(pool)
        self.assertEqual((exe.name, copies), ("pext-1.exe", 2))

    def test_a_folder_that_is_no_pool_is_refused(self):
        with tempfile.TemporaryDirectory() as folder, self.assertRaisesRegex(cc.InputError, "nor a pool"):
            cc.side(pathlib.Path(folder))

    def test_a_pool_of_two_images_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            pool = pathlib.Path(folder)
            write_pool(pool)
            (pool / "pext-1.exe").write_bytes(build_pe())
            (pool / "pext-2.exe").write_bytes(build_pe(code=b"\xcc" * 16))
            with self.assertRaisesRegex(cc.InputError, "2 distinct images"):
                cc.side(pool)


DISASSEMBLY = """
a.exe:\tfile format coff-x86-64

Disassembly of section .text:

0000000140001000 <.text>:
140001000:     \tpush\trbx
140001001:     \tmov\trax, qword ptr [rip + 0x1ff8] # 0x140003000
140001008:     \tje\t0x140001010 <.text+0x10>
14000100a:     \tcall\t0x140005000 <.text+0x4000>
14000100f:     \tret
140001010:     \tint3
140001011:     \tint3
140001012:     \tmovzx\teax, byte ptr [r12 + rdx + 0x2010]
140001018:     \tmov\tecx, dword ptr [rbp + 0x22a0]
14000101e:     \tret
"""


class Disassembly(unittest.TestCase):
    def test_lines_are_read_and_comments_dropped(self):
        instructions = cc.parse_disassembly(DISASSEMBLY)
        self.assertEqual(instructions[1], (0x140001001, "mov\trax, qword ptr [rip + 0x1ff8]"))
        self.assertEqual(len(instructions), 10)

    def test_att_syntax_is_refused(self):
        with self.assertRaisesRegex(cc.InputError, "AT&T"):
            cc.parse_disassembly("140001001:\tmovq\t0x1ff8(%rip), %rax\n")

    def test_chunks_cut_at_padding_and_at_function_starts(self):
        instructions = cc.parse_disassembly(DISASSEMBLY)
        cut = cc.chunks(instructions, (0x140001000, 0x140001018))
        self.assertEqual([len(c) for c in cut], [5, 1, 2])

    def test_padding_at_a_functions_end_is_left_out(self):
        padded = [(0, "ret"), (1, "nop word ptr cs:[rax + rax]"), (11, "nop")]
        self.assertEqual(cc.chunks(padded, ()), [[(0, "ret")]])


class Normalise(unittest.TestCase):
    RANGES = ((0x2000, 0x3000),)

    def test_rip_relative_displacement(self):
        self.assertEqual(cc.normalise("mov\trax, qword ptr [rip + 0x1ff8]", 0, 0, self.RANGES),
                         "mov\trax, qword ptr [rip+D]")

    def test_branch_inside_the_chunk_is_an_offset(self):
        self.assertEqual(cc.normalise("je\t0x140001010 <.text+0x10>", 0x140001000, 0x140001020, ()),
                         "je +0x10")

    def test_call_outside_the_chunk_is_external(self):
        self.assertEqual(cc.normalise("call\t0x140005000 <.text+0x4000>", 0x140001000, 0x140001020, ()),
                         "call EXT")

    def test_a_displacement_into_a_data_section_is_replaced(self):
        self.assertEqual(cc.normalise("movzx\teax, byte ptr [r12 + rdx + 0x2010]", 0, 0, self.RANGES),
                         "movzx\teax, byte ptr [r12 + rdx + R]")

    def test_a_field_offset_and_an_immediate_are_kept(self):
        self.assertEqual(cc.normalise("mov\tecx, dword ptr [rbp + 0x1a0]", 0, 0, self.RANGES),
                         "mov\tecx, dword ptr [rbp + 0x1a0]")
        self.assertEqual(cc.normalise("mov\tecx, 0x2010", 0, 0, self.RANGES), "mov\tecx, 0x2010")


def body(*instructions: str) -> tuple[str, ...]:
    return tuple(instructions)


class Verdict(unittest.TestCase):
    def test_the_same_chunks_at_other_addresses_are_the_same(self):
        a = [(0x1000, body("push rbx", "ret")), (0x1010, body("xor eax, eax", "ret"))]
        b = [(0x1000, body("xor eax, eax", "ret")), (0x1008, body("push rbx", "ret"))]
        result = cc.compare(a, b)
        self.assertTrue(result.same)
        self.assertEqual(result.moved, 2)

    def test_a_changed_instruction_differs(self):
        a = [(0x1000, body("push rbx", "ret"))]
        b = [(0x1000, body("push rsi", "ret"))]
        result = cc.compare(a, b)
        self.assertFalse(result.same)
        self.assertEqual((sum(result.only_a.values()), sum(result.only_b.values())), (1, 1))

    def test_two_functions_without_padding_between_them_are_the_same(self):
        first, second = body("push rbx", "ret"), body("mov rax, rcx", "jmp EXT")
        a = [(0x1000, first), (0x1008, second)]
        b = [(0x1000, first + second)]
        self.assertTrue(cc.compare(a, b).same)

    def test_a_join_that_changes_an_instruction_still_differs(self):
        first, second = body("push rbx", "ret"), body("mov rax, rcx", "jmp EXT")
        a = [(0x1000, first), (0x1008, second)]
        b = [(0x1000, first + body("mov rax, rdx", "jmp EXT"))]
        self.assertFalse(cc.compare(a, b).same)

    def test_a_join_of_one_function_with_itself_needs_two_copies(self):
        one = body("ret",)
        only_a, only_b = cc.merge_split_runs(Counter({one: 1}), Counter({one + one: 1}))
        self.assertEqual((sum(only_a.values()), sum(only_b.values())), (1, 1))


if __name__ == "__main__":
    unittest.main()
