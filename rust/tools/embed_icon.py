"""Inject RT_ICON / RT_GROUP_ICON resources from an .ico into a PE32+ exe by appending a .rsrc section.
Usage: python embed_icon.py <exe> <icon.ico>
"""
import struct, sys

def align(v, a):
    return (v + a - 1) // a * a

def build_rsrc(ico_bytes, rsrc_rva):
    # parse ICO
    reserved, typ, count = struct.unpack_from("<HHH", ico_bytes, 0)
    assert reserved == 0 and typ == 1
    frames = []
    for i in range(count):
        w, h, cc, res, planes, bpp, size, off = struct.unpack_from("<BBBBHHII", ico_bytes, 6 + i * 16)
        frames.append((w, h, cc, res, planes, bpp, ico_bytes[off:off + size]))
    n = len(frames)
    # layout offsets
    off_root = 0
    off_ti = 32                      # RT_ICON dir (3)
    off_ii = off_ti + 16 + 8 * n     # per-icon name dirs (entries point straight to data entries)
    off_gi = off_ii + 24 * n         # RT_GROUP_ICON dir (14)
    off_gid = off_gi + 24            # group name dir
    off_data = off_gid + 24          # data entries: n icons + 1 group
    off_raw = align(off_data + 16 * (n + 1), 4)

    buf = bytearray(off_raw)
    def put(off, fmt, *vals):
        struct.pack_into(fmt, buf, off, *vals)
    def put_dir(off, ids):
        put(off, "<IIHHHH", 0, 0, 0, 0, 0, len(ids))
    # root
    put_dir(off_root, [3, 14])
    put(off_root + 16, "<II", 3, off_ti | 0x80000000)
    put(off_root + 24, "<II", 14, off_gi | 0x80000000)
    # RT_ICON
    put_dir(off_ti, list(range(1, n + 1)))
    for i in range(n):
        put(off_ti + 16 + i * 8, "<II", i + 1, (off_ii + i * 24) | 0x80000000)
    # icon name dirs -> data entries (language entries point directly at data entries)
    for i in range(n):
        d = off_ii + i * 24
        put_dir(d, [1033])
        put(d + 16, "<II", 1033, off_data + i * 16)
    # RT_GROUP_ICON
    put_dir(off_gi, [1])
    put(off_gi + 16, "<II", 1, off_gid | 0x80000000)
    put_dir(off_gid, [1033])
    put(off_gid + 16, "<II", 1033, off_data + n * 16)
    # raw data
    raw = bytearray()
    icon_rvas = []
    for i, (w, h, cc, res, planes, bpp, png) in enumerate(frames):
        icon_rvas.append(rsrc_rva + off_raw + len(raw))
        raw.extend(png)
        while len(raw) % 4:
            raw.append(0)
    # group icon data
    grp = bytearray(struct.pack("<HHH", 0, 1, n))
    for i, (w, h, cc, res, planes, bpp, png) in enumerate(frames):
        grp.extend(struct.pack("<BBBBHHIH", w, h, cc, res, 1, 32, len(png), i + 1))
    grp_rva = rsrc_rva + off_raw + len(raw)
    raw.extend(grp)
    # data entries
    for i, (w, h, cc, res, planes, bpp, png) in enumerate(frames):
        put(off_data + i * 16, "<IIII", icon_rvas[i], len(png), 0, 0)
    put(off_data + n * 16, "<IIII", grp_rva, len(grp), 0, 0)
    buf.extend(raw)
    vsize = len(buf)
    return bytes(buf), vsize

def patch(exe_path, ico_path, out_path=None):
    d = bytearray(open(exe_path, "rb").read())
    ico = open(ico_path, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3c)[0]
    assert d[pe:pe + 4] == b"PE\0\0"
    mach, nsec, ts, sym, nsym, opt_size, chars = struct.unpack_from("<HHIIIHH", d, pe + 4)
    opt = pe + 24
    magic = struct.unpack_from("<H", d, opt)[0]
    assert magic == 0x20b, "PE32+ only"
    sec_tab = opt + opt_size
    size_of_headers = struct.unpack_from("<I", d, opt + 60)[0]
    file_align = struct.unpack_from("<I", d, opt + 36)[0]
    sect_align = struct.unpack_from("<I", d, opt + 32)[0]
    assert sec_tab + (nsec + 1) * 40 <= size_of_headers, "no room for section header"
    max_virt = 0
    max_raw = 0
    for i in range(nsec):
        name, vs, va, rs, rp, rel, ln, nd, nr, fl = struct.unpack_from("<8sIIIIIIHHI", d, sec_tab + i * 40)
        assert name.rstrip(b"\0") != b".rsrc", "already has .rsrc"
        max_virt = max(max_virt, va + max(vs, rs))
        max_raw = max(max_raw, rp + rs)
    new_va = align(max_virt, sect_align)
    new_raw = align(len(d), file_align)
    blob, vsize = build_rsrc(ico, new_va)
    raw_size = align(len(blob), file_align)
    # section header
    sh = sec_tab + nsec * 40
    struct.pack_into("<8sIIIIIIHHI", d, sh, b".rsrc\0\0\0", vsize, new_va, raw_size, new_raw, 0, 0, 0, 0, 0x40000040)
    # headers
    struct.pack_into("<H", d, pe + 6, nsec + 1)
    new_size_of_image = align(new_va + vsize, sect_align)
    struct.pack_into("<I", d, opt + 56, new_size_of_image)
    size_init = struct.unpack_from("<I", d, opt + 8)[0]
    struct.pack_into("<I", d, opt + 8, size_init + raw_size)
    # data directory[2] = resource
    dd = opt + 112
    struct.pack_into("<II", d, dd + 2 * 8, new_va, vsize)
    # pad file and append
    if len(d) < new_raw:
        d.extend(b"\0" * (new_raw - len(d)))
    d.extend(blob)
    d.extend(b"\0" * (raw_size - len(blob)))
    # PE checksum
    cks_off = opt + 64
    struct.pack_into("<I", d, cks_off, 0)
    total = 0
    n32 = len(d) // 4
    for i in range(n32):
        total += struct.unpack_from("<I", d, i * 4)[0]
        if total > 0xFFFFFFFF:
            total = (total & 0xFFFFFFFF) + (total >> 32)
    if len(d) % 4:
        tail = d[n32 * 4:] + b"\0" * (4 - len(d) % 4)
        total += struct.unpack("<I", tail)[0]
        if total > 0xFFFFFFFF:
            total = (total & 0xFFFFFFFF) + (total >> 32)
    total = (total & 0xFFFF) + (total >> 16)
    total = (total & 0xFFFF) + (total >> 16)
    checksum = (total + len(d)) & 0xFFFFFFFF
    struct.pack_into("<I", d, cks_off, checksum)
    open(out_path or exe_path, "wb").write(d)
    print(f"patched {out_path or exe_path}: .rsrc rva=0x{new_va:x} vsize=0x{vsize:x} raw=0x{raw_size:x} file=0x{len(d):x}")

if __name__ == "__main__":
    patch(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
