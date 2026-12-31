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

## The minimise button, on screen

`boot-minimise.png` is a 1280x768 frame of the viewer window under the 2026
window server built from source with `docs/desktop/patches/orbital-minimise.patch`
applied (build 53005626134, commit 8c5174c0b). `boot-minimise-titlebar.png` is
the same frame's title bar at 6x. The title bar shows three controls: the drawn
minimise bar, the maximise glyph and the close button.

The window is opened without a pointer: the serial console takes a login
(`root` / `password`) and a GUI app started there opens a window in the running
session. `cosmic-term` cannot be used for this because it draws its own
headerbar; `viewer /usr/share/ui/background.jpg` is a server-decorated window,
so its title bar is orbital's.

Proof that the bar is the patch and not the app: the same app, the same image
otherwise, captured under the stock 2026 window server, differs in exactly 16
pixels - an 8x2 rectangle at x 1103..1110, y 49..50, the bar's computed
position. Those pixels are (48,49,50) in the stock frame and (235,235,235) in
this one.

The click itself is not shown: the guest has no working pointer in QEMU, so
"the button hides the window" is written and reviewed, not observed.

Capture script: `/workspace/tc/boot16.sh w6 /workspace/tc/orb-min2.iso 'viewer /usr/share/ui/background.jpg'`
d52cccbfe82dc8de9e5d3b29d34b21ce984889a213a25f633001eff6a70989ea  docs/desktop/boot-minimise.png
d642397ab72bade7c59d5f5b961e698cb70cee86565949858ceb0df48c334039  docs/desktop/boot-minimise-titlebar.png

## The Windows-style desktop

`windows-look.png` is the shell from commit 9196bc68d, injected over
`/usr/bin/launcher` in the official image together with the 2026 window server
(the window list needs it), booted and logged in. It shows the centred 48 pixel
taskbar with the Start mark and four pinned icons, the clock with the date under
it, the icon column down the left edge, and the wallpaper bloom.

What it still does not have, compared with the current Windows: its own bitmap
font instead of a system UI font, monochrome rectangle icons instead of
colour icons, no working search in the Start panel (the field is drawn but
does not take typing, which breaks the rule that a control must do something),
no tray icons or notification centre, no rounded window corners or translucent
material, and a procedural wallpaper rather than a photographic one.

Capture script: `/workspace/tc/boot12.sh win4 /workspace/tc/win4.iso 25 92 "u,s,e,r,tab,ret"`
b8cd9b88355c7000cc17d9afadfe8b51124219e9775303024b8142c6f10080e7  docs/desktop/windows-look.png
