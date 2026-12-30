# Putting the shell into the image

Two edits, applied together, once `shell/` compiles for the redox target.

## 1. Add the package

`config/desktop.toml`, in `[packages]`:

```toml
redox-desktop-shell = {}
```

The recipe already exists at `recipes/gui/redox-desktop-shell/recipe.toml` and
builds the crate from this repository's `shell/` directory through a cookbook
`path` source, so no second repository is needed.

## 2. Replace the launcher with the shell

`config/desktop-minimal.toml` starts the session with:

```toml
[[files]]
path = "/usr/lib/init.d/20_orbital"
data = """
requires_weak 10_net.target 20_audiod.service
nowait VT=3 orbital orblogin launcher
"""
```

`orbital` spawns its first argument as the login manager (`orblogin`), and
`orblogin` spawns the session program (`launcher`, the orbutils panel). Our
shell takes that last slot, so `config/desktop.toml` overrides the same file:

```toml
[[files]]
path = "/usr/lib/init.d/20_orbital"
data = """
requires_weak 10_net.target 20_audiod.service
nowait VT=3 orbital orblogin redox-desktop-shell
"""
```

Until that override is in place, cooking the package installs a binary that
never runs. That is why the package entry and this override must land together,
and why neither is in the tree while `main.rs` is still uncompiled.

## Verifying

After a build, boot the image and look at the bottom of the screen: the
taskbar is the shell's, not the orbutils launcher. If the screen is empty, the
session program died - check the VT 3 log on the image (`/var/log/`) before
touching the drawing code.
