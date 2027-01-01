# Booting this on a real machine

Download (681,574,400 bytes):

    https://github.com/mohamedelmouge/redox/releases/download/shell-live/redox-shell-live.iso

sha256 `e92f8bb4c42764220eaa65ff490874387a266662572b28267a9a020b47dc73ab`

That file is byte-identical to the image booted in this project: the official
Redox 2025-12-25 ISO with `/usr/bin/redox-desktop-shell` added, `/etc/tz`
holding `2`, and `/usr/lib/init.d/20_orbital` starting the shell as the orbital
session. The captures in this directory come from that exact file.

## Windows, without a USB stick

With the QEMU Windows build installed (default path shown):

    "C:\Program Files\qemu\qemu-system-x86_64.exe" ^
      -m 1000 -smp 2 ^
      -cdrom C:\path\to\redox-shell-live.iso ^
      -boot d ^
      -device virtio-vga ^
      -serial file:C:\path\to\redox-serial.log

If `virtio-vga` is refused, use `-vga std`. The serial log is worth keeping: it
names the reason if the desktop does not come up.

## USB stick

The image is a boot area followed by a RedoxFS filesystem, not an ISO 9660
filesystem. In Rufus choose **DD mode** (or use `dd` on Linux/macOS); ISO mode
rewrites the layout and the result will not boot.

## What to expect, and what is not there

Known from the QEMU boots in this repository:

- Keyboard works. F1 opens the Start menu, the arrow keys move the selection,
  Enter launches the selected entry.
- The desktop is there from boot: wallpaper, five desktop icons, taskbar with
  the Start button and a clock.
- The clock adds the two hours in `/etc/tz` to the machine's UTC clock.

Not proven, and worth saying before anyone boots it:

- **Mouse.** No mouse input reached the guest in any QEMU configuration tried
  here (relative motion, absolute usb-tablet, click injection). It is not known
  whether that is QEMU or the image, so treat clicking as untested on hardware.
- **Display.** Only `virtio-vga` and the standard VGA console have been used.
  Real laptop panels, and UEFI-only firmware with no legacy/CSM option, are
  untested. If the machine cannot boot legacy BIOS images, this will not start.
- **Network.** No Wi-Fi, and no wired networking has been verified in this
  image. Nothing here reaches the internet.
- **Persistence.** The image runs from the stick and is read-only in practice;
  no settings or files survive a reboot, and it installs nothing on the disk.
- **Sound.** `audiod` crashes during boot on this image. The desktop comes up
  without it.
