# Real typeface in the chrome - state and next steps

## What is in the tree (commit "shell: draw the chrome with a real typeface")
- `shell/Cargo.toml`: `rusttype = "0.9"`. Not `orbfont`: orbfont 0.4 depends on
  orbclient 0.4 and the shell draws into an orbclient 0.3 window.
- `shell/src/face.rs`: `Face` loads a TrueType file, rasterizes glyphs with
  rusttype, caches coverage per `(char, px)`, measures real advances.
  `IMAGE_FONTS` tries `/usr/share/fonts/Sans/Fira/Regular.ttf`, then Medium,
  then Mono. `Face::from_image()` returns `None` when there is no font file.
- `shell/src/surface.rs`: `Surface` grew `text_width(size, text)` and
  `text_on(x, y, size, ink, backdrop, text)`. Both have defaults that keep the
  5x7 bitmap behaviour, so `Recorder` and every layout test are unchanged.
- `shell/src/render.rs`: clock, date, search field, captions, tile labels and
  the footer now measure with `s.text_width` and draw with `text_on`, passing
  the fill they painted as the backdrop.
- `shell/src/main.rs`: `OrbitalSurface` holds `Option<&Face>`, blends glyph
  coverage into the backdrop per pixel, and falls back to the bitmap table when
  the image has no font. It prints the font path it used on stderr.
- `.github/workflows/shell.yml`: host tests now run `cargo test --lib` (the
  library has a crate dependency now, so `rustc --test src/lib.rs` cannot
  resolve it). 60 tests pass on the host.

## Next steps, in order
1. Mint a fine-grained token (Contents + Workflows write), push `known-good`,
   dispatch `build-shell` from the browser UI, delete the token, verify 401.
2. Download the artifact, inject into a copy of `/tmp/fsw2.img` as
   `/usr/bin/launcher`, `cat /tmp/bo.bin IMG > winN.iso`, boot with
   `boot12.sh winN winN.iso 25 95 "u,s,e,r,tab,ret,f1,f,i"`.
3. Check the frame: proportional text, no overlap in the clock/tray, the search
   field still shows what was typed, labels still centred under their tiles.
   The shell's stderr line names the font file it loaded - check `winN.ser`.
4. Measure cost for the report: RSS of the shell before/after (serial console
   `ps`), Fira file size resident, and boot-to-desktop wall clock in the same
   QEMU setup (the early/late frames give the timing).
5. Publish a fresh VirtualBox image the same way as tag `shell-win` (vhd with
   footer + raw img, sha256, verified-vs-not), e.g. tag `shell-win-font`.
6. Only then consider Selawik for Segoe metrics: drop the TTF into the image at
   `/usr/share/fonts/Sans/Selawik/Regular.ttf` and put it first in `IMAGE_FONTS`.
