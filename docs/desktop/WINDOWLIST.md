# Window list: what the taskbar needs from Orbital

The taskbar draws one button per open window. Today it draws none, because
nothing tells it which windows exist. This is the missing piece and this is the
shape I plan to add, so the work is reviewable before any code moves.

## What exists

`orbital` owns the window list. Its scheme (`/scheme/orbital`) speaks a byte
protocol: a request code followed by a payload, handled in `src/scheme.rs`. The
compositor keeps `windows: BTreeMap<usize, Window>`, `order: OrderedWindows`
and a focused id, and it already has to answer "which window is under the
pointer" for clicks.

`orbclient` is the client side of the same protocol and is what the shell uses.

## The request

One new request code, `EVENT_LIST_WINDOWS`:

- Request: the code alone.
- Reply: a count `u32`, then per window:
  - `id: u32`
  - `flags: u32` with bit 0 focused, bit 1 hidden (minimised), bit 2 unclosable
  - `title` length `u32` and that many bytes of the window title

Read-only and side-effect free, so a shell can poll it whenever it repaints
instead of needing an event subscription. Polling costs one round trip per
repaint; if that shows up in profiles, the follow-up is a change event pushed
whenever a window opens, closes, hides or takes focus.

## The actions the buttons need

Two existing operations, already in the protocol, do the work:

- focus: the same request the compositor uses when a window is clicked.
- minimise: the `hidden` flag, which the minimise button patch already sets
  (`window.hidden = true` plus a redraw and a focus hand-off).

Restoring a minimised window is the same flag cleared, plus focus.

## What changes where

1. `orbital/src/scheme.rs`: handle the new request code and serialise the list.
2. `orbclient`: add `Window::list()` returning the same struct the shell uses.
3. `shell/src/main.rs`: replace `window_list()` (currently a stub returning an
   empty vec) with that call, and make the taskbar's window button click focus
   or restore the window it names.
4. `recipes/gui/orbital`: point at the fork that carries the patch, the way the
   shell recipe points at this repository.

## Why it is not in this build

The image currently builds against upstream `orbital`. Changing the scheme means
forking orbital, carrying a patch, and a build that has to be re-verified from
scratch. That lands after the current image build is green, so a scheme change
and an image that does not build never arrive together.
