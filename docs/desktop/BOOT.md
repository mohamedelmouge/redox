# Boot captures

Both images come from the same QEMU run of `shell-clock.iso`: the official
Redox 2025-12-25 ISO with our shell added at `/usr/bin/redox-desktop-shell` and
the orbital session line in `/usr/lib/init.d/20_orbital` changed from
`orbital orblogin launcher` to `orbital redox-desktop-shell`.

QEMU was started with `-display none` and a monitor socket; both frames were
taken with the monitor's own `screendump` command, so neither can be a host
render. The run's serial log goes to a file and shows `activate 3` with no
panic and no loader error.

| file | when | size | sha256 |
| --- | --- | --- | --- |
| `boot-console.png` | t+25s, VGA text console during boot | 720x400 | see `sha256sum` |
| `boot-shell.png` | t+72s, after the shell is up | 1024x768 | see `sha256sum` |

`boot-shell.png` shows the shell's desktop: five desktop icons with their
glyphs, the taskbar with the Start button, and the clock reading 12:05 while
the capture was taken at 10:05 UTC. The image carries `/etc/tz` with `2`, which
is the hour offset the shell adds to Redox's UTC clock because the image ships
no timezone database.

The capture script is `/workspace/tc/boot11.sh` on the build machine:

    ./boot11.sh clk /workspace/tc/shell-clock.iso 25 72
d43043f542037b94943dafcebc80b6ce6b17dc2790378f7b06acf89b88751442  docs/desktop/boot-shell.png
cbf800ac00c1378c6ceef5a71e31bcc83ddd8cdfbea1990de2b9261090332e02  docs/desktop/boot-console.png
433db93198f31d78e8a6e63ffb999c6b48b5b9045ed5cfd13ba33e6d6d33f8b7  docs/desktop/boot-startmenu.png
95cfb518dd09f23f212bcafbd12fdba86e4a7ead8382f70b5cfc70eb03b1e38a  docs/desktop/boot-startmenu-console.png
