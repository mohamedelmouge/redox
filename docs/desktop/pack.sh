#!/bin/bash
# pack.sh IN.iso OUTDIR NAME
# raw .img (the ISO bytes exactly) + fixed-disk .vhd (same bytes + 512-byte
# Connectix footer) + .zip of the vhd + SHA256SUMS. Layout per Microsoft's VHD
# spec (footer fields at their documented offsets).
set -e
IN=$1; OUT=$2; NAME=$3
mkdir -p "$OUT"
IMG="$OUT/$NAME.img"; VHD="$OUT/$NAME.vhd"
cp "$IN" "$IMG"
python3 - "$IMG" "$VHD" <<'PY'
import sys, struct, uuid
img, vhd = sys.argv[1], sys.argv[2]
data = open(img,'rb').read()
size = len(data)
# The footer's geometry has to cover the whole disk: VirtualBox checks it and
# QEMU does not, so a geometry one cylinder short gives a disk that boots here
# and is refused there. Cylinders are rounded up from the image size.
heads, spt = 16, 63
cyl = (size + heads * spt * 512 - 1) // (heads * spt * 512)
f = bytearray(512)
f[0:8]   = b'conectix'
f[8:12]  = struct.pack('>I', 0x00000002)          # features: reserved
f[12:16] = struct.pack('>I', 0x00010000)          # file format version 1.0
f[16:24] = struct.pack('>Q', 0xFFFFFFFFFFFFFFFF)  # data offset: none (fixed disk)
f[24:28] = struct.pack('>I', 0)                   # timestamp
f[28:32] = b'Redo'                               # creator application
f[32:36] = struct.pack('>I', 0x00010000)          # creator version
f[36:40] = b'Wi2k'                                # creator host OS
f[40:48] = struct.pack('>Q', size)                # original size
f[48:56] = struct.pack('>Q', size)                # current size
f[56:58] = struct.pack('>H', cyl)
f[58]    = heads
f[59]    = spt
f[60:64] = struct.pack('>I', 2)                   # disk type: fixed
f[68:84] = uuid.uuid4().bytes                     # unique id
f[84:88] = struct.pack('>I', 0)                   # saved state
chk = (~sum(f)) & 0xFFFFFFFF                      # checksum over 0..64, field zeroed
f[64:68] = struct.pack('>I', chk)
open(vhd,'wb').write(data + bytes(f))
print('img %d bytes, vhd %d bytes, footer checksum %#x, geometry %d/%d/%d'
      % (size, size+512, chk, cyl, heads, spt))
PY
if [ "${SKIP_ZIP:-0}" = "1" ]; then (cd "$OUT" && sha256sum "$NAME.img" "$NAME.vhd" > SHA256SUMS && ls -l "$NAME.img" "$NAME.vhd" && cat SHA256SUMS); exit 0; fi
(cd "$OUT" && rm -f "$NAME.zip" \
  && sha256sum "$NAME.img" "$NAME.vhd" "$NAME.zip" > SHA256SUMS \
  && ls -l "$NAME.img" "$NAME.vhd" "$NAME.zip" && cat SHA256SUMS)
