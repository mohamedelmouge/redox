#!/usr/bin/env python3
"""mkdisk.py: wrap a RedoxFS image in a GPT disk the way the Redox installer
does, so the result is a normal PC disk instead of a bare filesystem.

Layout (sectors of 512):
    0        .. 33     GPT header + entries, with the BIOS bootloader written
                       over the front of the disk and a protective MBR on LBA0
    34       .. 2047   BIOS boot partition (bootloader.bios lives here)
    2048     .. 4095   EFI system partition, 1 MiB, FAT12, holds
                       /EFI/BOOT/BOOTX64.EFI = bootloader.efi
    4096     .. N-35   RedoxFS partition, the image we were given, verbatim
    N-33     .. N-2    backup GPT entries
    N-1                backup GPT header

The BIOS bootloader looks for the filesystem at a fixed 2 MiB, which is where
sector 4096 puts it.
"""
import binascii
import os
import struct
import sys
import uuid

SEC = 512
MIB = 1024 * 1024
SECTORS_PER_MIB = MIB // SEC

# Fixed GUIDs so the same inputs give the same disk.
DISK_GUID = uuid.UUID("6f1d1b40-6a71-4c2e-9c02-1f2a5c3d7e01").bytes_le
PART_GUIDS = [
    uuid.UUID("6f1d1b41-6a71-4c2e-9c02-1f2a5c3d7e02").bytes_le,
    uuid.UUID("6f1d1b42-6a71-4c2e-9c02-1f2a5c3d7e03").bytes_le,
    uuid.UUID("6f1d1b43-6a71-4c2e-9c02-1f2a5c3d7e04").bytes_le,
]
TYPE_BIOS = uuid.UUID("21686148-6449-6E6F-744E-656564454649").bytes_le
TYPE_EFI = uuid.UUID("C12A7328-F81F-11D2-BA4B-00A0C93EC93B").bytes_le
TYPE_LINUX_FS = uuid.UUID("0FC63DAF-8483-4772-8E79-3D69D8477DE4").bytes_le

BIOS_FIRST, BIOS_LAST = 34, 2047
EFI_FIRST, EFI_LAST = 2048, 4095
RFS_FIRST = 4096


def fat12(efi_bytes, total_sectors=2048):
    """A minimal FAT12 volume holding one file: /EFI/BOOT/BOOTX64.EFI."""
    reserved, numfats, spf, root_entries, spc = 1, 2, 6, 32, 1
    root_sectors = (root_entries * 32 + SEC - 1) // SEC
    data_start = reserved + numfats * spf + root_sectors
    clusters = (total_sectors - data_start) // spc
    assert clusters < 4085, "not FAT12 any more"
    vol = bytearray(total_sectors * SEC)

    bs = bytearray(SEC)
    bs[0:3] = b"\xEB\x3C\x90"
    bs[3:11] = b"MSWIN4.1"
    struct.pack_into("<H", bs, 11, SEC)
    bs[13] = spc
    struct.pack_into("<H", bs, 14, reserved)
    bs[16] = numfats
    struct.pack_into("<H", bs, 17, root_entries)
    struct.pack_into("<H", bs, 19, total_sectors)
    bs[21] = 0xF0
    struct.pack_into("<H", bs, 22, spf)
    struct.pack_into("<H", bs, 24, 32)
    struct.pack_into("<H", bs, 26, 64)
    struct.pack_into("<I", bs, 28, 0)
    struct.pack_into("<I", bs, 32, 0)
    bs[36] = 0x80
    bs[38] = 0x29
    struct.pack_into("<I", bs, 39, 0x5245444F)
    bs[43:54] = b"REDOXEFI   "
    bs[54:62] = b"FAT12   "
    bs[510:512] = b"\x55\xAA"
    vol[0:SEC] = bs

    fat = bytearray(spf * SEC)
    def setfat(i, val):
        off = i + i // 2
        if i & 1:
            fat[off] = (fat[off] & 0x0F) | ((val << 4) & 0xF0)
            fat[off + 1] = (val >> 4) & 0xFF
        else:
            fat[off] = val & 0xFF
            fat[off + 1] = (fat[off + 1] & 0xF0) | ((val >> 8) & 0x0F)

    efi_cluster, boot_cluster = 2, 3
    per = SEC * spc
    need = (len(efi_bytes) + per - 1) // per
    file_clusters = list(range(4, 4 + need))
    assert 4 + need <= clusters + 2

    setfat(0, 0xFF8)
    setfat(1, 0xFFF)
    setfat(efi_cluster, 0xFFF)
    setfat(boot_cluster, 0xFFF)
    for i, c in enumerate(file_clusters):
        setfat(c, file_clusters[i + 1] if i + 1 < len(file_clusters) else 0xFFF)

    for n in range(numfats):
        start = (reserved + n * spf) * SEC
        vol[start:start + len(fat)] = fat

    def dirent(name, ext, attr, cluster, size):
        e = bytearray(32)
        e[0:8] = name.ljust(8).encode()
        e[8:11] = ext.ljust(3).encode()
        e[11] = attr
        struct.pack_into("<H", e, 26, cluster)
        struct.pack_into("<I", e, 28, size)
        return e

    root = reserved + numfats * spf
    # the volume label entry has to come first in the root directory
    vol[root * SEC:(root + 1) * SEC] = (
        bytes(dirent("REDOXEFI", "", 0x08, 0, 0))
        + bytes(dirent("EFI", "", 0x10, efi_cluster, 0))
    )

    def put_dir(cluster, parent_cluster, entries):
        off = (data_start + (cluster - 2) * spc) * SEC
        buf = bytearray(per)
        dot = bytearray(32)
        dot[0:11] = b".          "
        dot[11] = 0x10
        struct.pack_into("<H", dot, 26, cluster)
        dotdot = bytearray(32)
        dotdot[0:11] = b"..         "
        dotdot[11] = 0x10
        struct.pack_into("<H", dotdot, 26, 0 if parent_cluster == 0 else parent_cluster)
        buf[0:32] = dot
        buf[32:64] = dotdot
        o = 64
        for e in entries:
            buf[o:o + 32] = e
            o += 32
        vol[off:off + per] = buf

    put_dir(efi_cluster, 0, [dirent("BOOT", "", 0x10, boot_cluster, 0)])
    put_dir(boot_cluster, efi_cluster, [dirent("BOOTX64", "EFI", 0x20, file_clusters[0], len(efi_bytes))])

    for i, c in enumerate(file_clusters):
        off = (data_start + (c - 2) * spc) * SEC
        chunk = efi_bytes[i * per:(i + 1) * per]
        vol[off:off + len(chunk)] = chunk
    return bytes(vol)


def gpt_entry(type_guid, part_guid, first, last, name):
    e = bytearray(128)
    e[0:16] = type_guid
    e[16:32] = part_guid
    struct.pack_into("<Q", e, 32, first)
    struct.pack_into("<Q", e, 40, last)
    struct.pack_into("<Q", e, 48, 0)
    e[56:56 + len(name) * 2] = name.encode("utf-16-le")
    return bytes(e)


def gpt_header(current, backup, entries_lba, entries_crc, disk_guid, total):
    h = bytearray(92)
    h[0:8] = b"EFI PART"
    struct.pack_into("<I", h, 8, 0x00010000)
    struct.pack_into("<I", h, 12, 92)
    struct.pack_into("<Q", h, 24, current)
    struct.pack_into("<Q", h, 32, backup)
    struct.pack_into("<Q", h, 40, 34)
    struct.pack_into("<Q", h, 48, total - 34)
    h[56:72] = disk_guid
    struct.pack_into("<Q", h, 72, entries_lba)
    struct.pack_into("<I", h, 80, 128)
    struct.pack_into("<I", h, 84, 128)
    struct.pack_into("<I", h, 88, entries_crc)
    struct.pack_into("<I", h, 16, 0)
    struct.pack_into("<I", h, 16, binascii.crc32(bytes(h)) & 0xFFFFFFFF)
    return bytes(h)


def main(rfs_path, bios_path, efi_path, out_path, pad_bytes="0"):
    pad = int(pad_bytes)
    # Our image files carry leading zeros so that the filesystem header lands
    # at 2 MiB once the boot area is in front; the GPT partition holds the
    # filesystem itself, so that padding is dropped here.
    rfs_size = os.path.getsize(rfs_path) - pad
    bios = open(bios_path, "rb").read()
    efi = open(efi_path, "rb").read()
    assert rfs_size % SEC == 0, "filesystem image is not a whole number of sectors"
    rfs_sectors = rfs_size // SEC
    rfs_last = RFS_FIRST + rfs_sectors - 1
    total = rfs_last + 1 + 34
    disk_size = total * SEC

    with open(out_path, "wb") as out:
        out.truncate(disk_size)

        # bootloader at LBA0, then the protective MBR inside its first sector
        out.seek(0)
        out.write(bios)
        mbr = bytearray(bios[0:SEC])
        mbr[446:462] = struct.pack("<B3sB3sII", 0x00, b"\x00\x02\x00", 0xEE,
                                   b"\xFF\xFF\xFF", 1, min(total - 1, 0xFFFFFFFF))
        mbr[510:512] = b"\x55\xAA"
        out.seek(0)
        out.write(bytes(mbr))

        entries = (gpt_entry(TYPE_BIOS, PART_GUIDS[0], BIOS_FIRST, BIOS_LAST, "BIOS")
                   + gpt_entry(TYPE_EFI, PART_GUIDS[1], EFI_FIRST, EFI_LAST, "EFI")
                   + gpt_entry(TYPE_LINUX_FS, PART_GUIDS[2], RFS_FIRST, rfs_last, "REDOX"))
        entries = entries.ljust(128 * 128, b"\x00")
        entries_crc = binascii.crc32(entries) & 0xFFFFFFFF

        out.seek(1 * SEC)
        out.write(gpt_header(1, total - 1, 2, entries_crc, DISK_GUID, total))
        out.seek(2 * SEC)
        out.write(entries)
        out.seek(EFI_FIRST * SEC)
        out.write(fat12(efi))
        out.seek((total - 33) * SEC)
        out.write(entries)
        out.seek((total - 1) * SEC)
        out.write(gpt_header(total - 1, 1, total - 33, entries_crc, DISK_GUID, total))

        # the filesystem itself, copied in chunks
        out.seek(RFS_FIRST * SEC)
        with open(rfs_path, "rb") as src:
            src.seek(pad)
            while True:
                chunk = src.read(8 * MIB)
                if not chunk:
                    break
                out.write(chunk)

    print("disk %d bytes, %d sectors; BIOS %d-%d, EFI %d-%d, REDOX %d-%d (%d MiB)"
          % (disk_size, total, BIOS_FIRST, BIOS_LAST, EFI_FIRST, EFI_LAST,
             RFS_FIRST, rfs_last, rfs_size // MIB))


if __name__ == "__main__":
    main(*sys.argv[1:6])
