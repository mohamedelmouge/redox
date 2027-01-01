# Decorating the cosmic apps: what it would take

Written after finding that the window frame we draw is never used by the apps
built on libcosmic (the terminal, and anything else from that family). They ask
the window server for a window with no frame and draw their own header bar with
their own minimise, maximise and close buttons. The Redox-native apps (viewer,
editor, files) do use our frame, which is why our caption work shows on those
and nowhere else.

This note is a plan, not a change. It is here so the decision can be made with
the cost in view.

## What has to change

1. **The window server stops honouring the borderless request for top-level
   windows.** In `src/window.rs`, `Window::new` takes the borderless flag from
   the client. The change is to keep the flag but ignore it for windows that
   would otherwise have no frame, and draw the title bar as for any other
   window. Small: a few lines, and every existing caption behaviour then applies
   to those apps too (drag, minimise, maximise, close, hover once that works).

2. **The app's own header bar has to go, or the window gets two.** libcosmic
   draws a header with the title, the menu (File/Edit/View) and its own window
   buttons. If the server draws a title bar above it, the result is two bars and
   two sets of buttons. Removing the app's header is app work, per app: for
   cosmic-term and cosmic-files it means building them with their client-side
   decoration turned off. That is the expensive half, and it needs each app's
   source and its own build in this tree.

3. **Window sizing.** A window that expects to draw its own header reserves
   space for it. With the header gone the client area grows by that height; the
   server's frame height and the app's assumption have to agree, or the app
   leaves a strip of unused space or clips its content.

## What it costs

- Server side (1): small. One patch, one build, no app changes. Roughly the
  same size as the caption work already done.
- App side (2 and 3): the real work. Each cosmic app has to be built from source
  with its decorations off, and checked for the leftover header space. That is a
  per-app job with its own build and test cycle, and it has to be redone when
  those apps move.

## The cheaper option, if the answer is no

Leave the cosmic apps as they are. They look like cosmic, not like Windows, but
they work, and the native apps carry our frame. The desktop as a whole still
reads as ours: wallpaper, icons, taskbar, Start panel and its account row.

## What this does not fix

The close-button hover is still unverified on the apps that do use our frame,
and it is a separate problem: the position the redraw sees is not the position
the click uses. That has to be solved before the frame can show a hover at all,
for either family of apps.
